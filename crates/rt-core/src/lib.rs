//! The tsrs runtime library: what generated code needs beyond plain Rust.
//!
//! `tsrs build` copies this file into the crates it generates, so it must stay
//! a single file.
#![allow(dead_code)]

use std::fmt;
use std::rc::Rc;

/// A string that behaves like a JavaScript string.
///
/// It is stored as UTF-16, so `length` and indexing mean the same as in JS.
/// (Rust's own `String` is UTF-8.) Cloning is cheap: clones share the text
/// through an `Rc` until one of them is appended to.
// `derive` writes these trait implementations for us: copying, and `==`.
#[derive(Clone, PartialEq, Eq)]
pub struct Str {
    units: Rc<Vec<u16>>,
}

impl Str {
    pub fn new(text: &str) -> Str {
        Str::from_units(text.encode_utf16().collect())
    }

    /// From UTF-16 code units, which may include unpaired surrogates.
    pub fn from_units(units: Vec<u16>) -> Str {
        Str {
            units: Rc::new(units),
        }
    }

    pub fn units(&self) -> &[u16] {
        &self.units
    }

    /// `s.length`
    pub fn length(&self) -> i32 {
        // JS engines cap strings well below this.
        i32::try_from(self.units.len()).expect("string is too long")
    }

    /// `a + b + ...`, with one allocation however many parts there are.
    pub fn concat(parts: &[&Str]) -> Str {
        let total = parts.iter().map(|part| part.units.len()).sum();
        let mut units = Vec::with_capacity(total);
        for part in parts {
            units.extend_from_slice(&part.units);
        }
        Str::from_units(units)
    }

    /// `s += other`
    pub fn append(&mut self, other: Str) {
        // `make_mut` gives write access, copying the text first only if another
        // `Str` still shares it. Repeated appends therefore stay fast.
        Rc::make_mut(&mut self.units).extend_from_slice(&other.units);
    }

    /// `s[index]`. Stops where JS would give `undefined`.
    // `impl Into<f64>` accepts any type that converts to `f64`, here `f64` and `i32`.
    pub fn get(&self, index: impl Into<f64>) -> Str {
        let index = index.into();
        if index.fract() == 0.0 && index >= 0.0 && index < self.units.len() as f64 {
            Str::from_units(vec![self.units[index as usize]])
        } else {
            panic!(
                "string index {index} is out of range for length {}",
                self.units.len()
            );
        }
    }

    /// `s.slice(start, end)`
    pub fn slice(&self, start: impl Into<f64>, end: impl Into<f64>) -> Str {
        let start = self.position(start.into());
        let end = self.position(end.into());
        if start >= end {
            Str::from_units(Vec::new())
        } else {
            Str::from_units(self.units[start..end].to_vec())
        }
    }

    /// `s.slice(start)`
    pub fn slice_from(&self, start: impl Into<f64>) -> Str {
        self.slice(start, self.length())
    }

    /// Where a `slice` argument points, by the rules of JS: fractions are
    /// dropped, negative values count from the end, and the result is kept
    /// within the string.
    fn position(&self, value: f64) -> usize {
        let length = self.units.len() as f64;
        let whole = if value.is_nan() { 0.0 } else { value.trunc() };
        let from_start = if whole < 0.0 { length + whole } else { whole };
        from_start.clamp(0.0, length) as usize
    }
}

// `From<T>` is the standard conversion trait: it makes `Str::from(x)` work.
impl From<f64> for Str {
    /// The text JS produces for a number, such as `1e+21` or `NaN`.
    fn from(value: f64) -> Str {
        Str::new(ryu_js::Buffer::new().format(value))
    }
}

impl From<i32> for Str {
    fn from(value: i32) -> Str {
        Str::new(&value.to_string())
    }
}

impl From<bool> for Str {
    fn from(value: bool) -> Str {
        Str::new(if value { "true" } else { "false" })
    }
}

/// How a `Str` is shown in Rust error messages.
impl fmt::Debug for Str {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", String::from_utf16_lossy(&self.units))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> Str {
        Str::new(text)
    }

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
    #[should_panic(expected = "string index 3 is out of range for length 3")]
    fn indexing_past_the_end_stops() {
        s("abc").get(3);
    }

    #[test]
    #[should_panic(expected = "string index 0.5 is out of range")]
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
}
