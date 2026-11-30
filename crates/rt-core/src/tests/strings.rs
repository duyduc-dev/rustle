//! Strings and numbers as text.

use super::s;
use crate::*;

#[test]
fn length_counts_utf16_units() {
    assert_eq!(s("").length(), 0);
    assert_eq!(s("héllo").length(), 5);
    assert_eq!(s("😀").length(), 2);
}

#[test]
fn indexing_returns_one_unit() {
    assert_eq!(s("abc").get(1), s("b"));
    // Half of a surrogate pair, as in JS.
    assert_eq!(s("😀").get(0.0).units(), [0xD83D]);
}

#[test]
#[should_panic(expected = "index 3 is out of range for length 3")]
fn indexing_past_the_end_stops() {
    s("abc").get(3);
}

#[test]
#[should_panic(expected = "index 0.5 is out of range")]
fn indexing_with_a_fraction_stops() {
    s("abc").get(0.5);
}

#[test]
fn slice_follows_js() {
    let text = s("hello");
    assert_eq!(text.slice(1, 3), s("el"));
    assert_eq!(text.slice(-3, 5), s("llo"));
    assert_eq!(text.slice(1.9, -1.9), s("ell"));
    assert_eq!(text.slice(3, 1), s(""));
    assert_eq!(text.slice(f64::NAN, f64::INFINITY), s("hello"));
    assert_eq!(text.slice_from(-100), s("hello"));
    assert_eq!(text.slice_from(100), s(""));
}

#[test]
fn appending_does_not_change_other_copies() {
    let mut a = s("a");
    let b = a.clone();
    a.append(s("b"));
    a.append(a.clone());
    assert_eq!(a, s("abab"));
    assert_eq!(b, s("a"));
}

#[test]
fn equality_ignores_how_text_is_stored() {
    let one = s("a");
    let shared = Str::from_units(vec![97]);
    assert_eq!(one, shared);
    assert!(one == "a" && shared == "a");
    assert!(one != "ab" && s("") != "a" && s("") == "");
    assert!(s("😀") == "😀");
}

#[test]
fn appending_to_a_single_unit() {
    let mut text = s("abc").get(0);
    text.append(text.clone());
    text.append(s("z"));
    assert_eq!(text, s("aaz"));
    assert_eq!(s("hello").slice(1, 2), s("e"));
}

#[test]
fn a_literal_is_made_once_and_never_changes() {
    let first = Str::literal(0, "a long literal");
    // The second call does not look at its text: the literal exists.
    let mut second = Str::literal(0, "a long literal");
    assert!(std::ptr::eq(first.units(), second.units()));
    second.append(s("!"));
    assert_eq!(second, s("a long literal!"));
    assert_eq!(Str::literal(0, "a long literal"), s("a long literal"));
    // Numbers may be used in any order.
    assert_eq!(Str::literal(5, ""), s(""));
    assert_eq!(Str::literal(2, "xy"), s("xy"));
    assert_eq!(Str::literal_units(1, &[0xd800]).units(), [0xd800]);
}

#[test]
fn integers_are_written_plainly() {
    for value in [0, 7, -7, 10, 100, -1000, i32::MAX, i32::MIN] {
        assert_eq!(Str::from(value), s(&value.to_string()));
        assert_eq!(Str::from(f64::from(value)), s(&value.to_string()));
    }
    assert_eq!(Str::from(-0.0), s("0"));
    assert_eq!(Str::from(2147483648.0), s("2147483648"));
    assert_eq!(Str::from(-2147483649.0), s("-2147483649"));
    assert_eq!(Str::from(0.5), s("0.5"));
    assert_eq!(Str::from(f64::NAN), s("NaN"));
}

#[test]
fn appending_to_a_string_in_a_cell() {
    let cell = Field::new(Str::new(""));
    cell.append(Str::new("ab"));
    cell.append(cell.get());
    assert_eq!(cell.get(), "abab");
}

#[test]
fn numbers_are_written_as_in_js() {
    let cases = [
        (0.0, "0"),
        (-0.0, "0"),
        (1.5, "1.5"),
        (100.0, "100"),
        (1e21, "1e+21"),
        (1e-7, "1e-7"),
        (0.1 + 0.2, "0.30000000000000004"),
        (f64::NAN, "NaN"),
        (f64::NEG_INFINITY, "-Infinity"),
    ];
    for (value, text) in cases {
        assert_eq!(Str::from(value), s(text));
    }
}

/// Short texts are kept in the value, longer ones elsewhere: both must behave
/// the same, also where one turns into the other.
#[test]
fn strings_of_every_length_behave_alike() {
    for length in 0..20 {
        let text: String = ('a'..='z').take(length).collect();
        let built = s(&text);
        assert_eq!(built.units().len(), length);
        assert_eq!(built, Str::from_units(text.encode_utf16().collect()));
        assert_eq!(built.slice(0, 100), built);
        assert_eq!(Str::concat(&[&built, &built]), s(&text.repeat(2)));
        let mut grown = s("");
        let mut expected = String::new();
        for _ in 0..4 {
            let copy = grown.clone();
            grown.append(built.clone());
            // The copy made before is untouched.
            assert_eq!(copy, s(&expected));
            expected.push_str(&text);
            assert_eq!(grown, s(&expected));
        }
        assert_eq!(grown.to_upper_case(), s(&expected.to_uppercase()));
    }
    // Seven units where UTF-8 takes more bytes.
    for text in ["éééééé é", "😀😀😀a", "😀😀😀😀"] {
        assert_eq!(s(text).units().len(), text.encode_utf16().count());
        assert!(s(text) == text);
    }
}

/// Equal texts are one key, and any difference makes another, at every length.
#[test]
fn strings_as_keys_of_every_length() {
    let map: Map<Str, i32> = Map::new();
    let mut count = 0;
    for length in 0..40 {
        for changed in 0..=length {
            let mut units = vec![97; length];
            // The last round of each length changes nothing.
            if changed < length {
                units[changed] = 98;
            }
            map.set(Str::from_units(units.clone()), count);
            assert_eq!(map.get(&Str::from_units(units)), Some(count));
            count += 1;
        }
    }
    assert_eq!(map.size(), count);
}
