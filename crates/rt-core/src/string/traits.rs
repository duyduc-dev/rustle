//! Comparing strings, and turning values into them.

use super::Str;
use std::fmt;

// `==` between strings compares their text, however each one is stored.
impl PartialEq for Str {
    fn eq(&self, other: &Str) -> bool {
        let (a, b) = (self.units(), other.units());
        if a.len() != b.len() {
            return false;
        }
        // Comparing slices calls `memcmp`, which pays off only for longer ones.
        if a.len() <= 16 {
            a.iter().zip(b).all(|(a, b)| a == b)
        } else {
            a == b
        }
    }
}

impl Eq for Str {}

// So that a string can be a key of a `Map`.
impl std::hash::Hash for Str {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.units().hash(state);
    }
}

/// `s == "text"` when `s` is borrowed.
impl PartialEq<str> for Str {
    fn eq(&self, other: &str) -> bool {
        self.units().iter().copied().eq(other.encode_utf16())
    }
}

/// `s == "text"`, without building a second `Str`.
impl PartialEq<&str> for Str {
    fn eq(&self, other: &&str) -> bool {
        self.units().iter().copied().eq(other.encode_utf16())
    }
}

// `From<T>` is the standard conversion trait: it makes `Str::from(x)` work.
impl From<f64> for Str {
    /// The text JS produces for a number, such as `1e+21` or `NaN`.
    fn from(value: f64) -> Str {
        // Whole numbers are common and much quicker to write. `-0` is written
        // as `0`, as JS does, and `NaN` is not equal to anything.
        let whole = value as i32;
        if f64::from(whole) == value {
            return Str::from(whole);
        }
        Str::from_ascii(ryu_js::Buffer::new().format(value))
    }
}

impl From<i32> for Str {
    fn from(value: i32) -> Str {
        // The digits come out last first, so they fill a buffer from its end.
        // The longest is `-2147483648`.
        let mut units = [0; 11];
        let mut at = units.len();
        let mut rest = value.unsigned_abs();
        loop {
            at -= 1;
            // `b'0'` is the code of the character `0`.
            units[at] = u16::from(b'0') + (rest % 10) as u16;
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        if value < 0 {
            at -= 1;
            units[at] = u16::from(b'-');
        }
        Str::from_slice(&units[at..])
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
        write!(f, "{:?}", String::from_utf16_lossy(self.units()))
    }
}
