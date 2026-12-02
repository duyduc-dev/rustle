//! `toUpperCase` and `toLowerCase` leave alone the letters that Node and Chrome
//! (checked: Chrome 158, Node 24) do not change, though Rust's newer Unicode
//! data does.

use super::s;

/// Each of these is the same in upper and lower case, as V8 has it.
const UNCHANGED: &[u32] = &[
    0x277, 0x27C, 0xA7DD, 0xA7E2, 0xAB4B, 0xAB4C, 0xAB6C, 0xAB6D, 0x1DF40, 0x1DF41, 0x1DF48,
    0x1DF49, 0x1DF4A, 0x1DF4B, 0x1DF4D, 0x1DF4E, 0x1DF51, 0x1DF52, 0x1DF68, 0x1DF69, 0x1DF6A,
    0x1DF6B, 0x1DF6C, 0x1DF6D, 0x1DF6E, 0x1DF6F, 0x1DF72, 0x1DF73, 0x1DF74, 0x1DF75, 0x1DF76,
    0x1DF77, 0x1DF78, 0x1DF79, 0x1DF7A, 0x1DF7B, 0x1DF7C, 0x1DF7D, 0x1DF7E, 0x1DF7F, 0x1DF95,
];

#[test]
fn letters_that_v8_does_not_change_stay() {
    for &code in UNCHANGED {
        let letter = char::from_u32(code).unwrap().to_string();
        assert_eq!(s(&letter).to_upper_case(), s(&letter), "upper U+{code:X}");
        assert_eq!(s(&letter).to_lower_case(), s(&letter), "lower U+{code:X}");
        // Among other text, and next to a letter that does change.
        let text = format!("a{letter}B");
        assert_eq!(
            s(&text).to_upper_case(),
            s(&format!("A{letter}B")),
            "U+{code:X} in text"
        );
        assert_eq!(
            s(&text).to_lower_case(),
            s(&format!("a{letter}b")),
            "U+{code:X} in text"
        );
    }
}

#[test]
fn ordinary_case_changes_still_happen() {
    assert_eq!(s("straße é ǆ").to_upper_case(), s("STRASSE É Ǆ"));
    assert_eq!(s("ΑΣ").to_lower_case(), s("ας"));
}
