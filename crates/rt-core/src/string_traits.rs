//! Comparing strings, and turning values into them.

use super::Str;
use std::fmt;

// `==` between strings compares their text, however each one is stored.
impl PartialEq for Str {
    fn eq(&self, other: &Str) -> bool {
        self.units() == other.units()
    }
}

impl Eq for Str {}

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
        Str::new(ryu_js::Buffer::new().format(value))
    }
}

impl From<i32> for Str {
    fn from(value: i32) -> Str {
        // Formats into a buffer on the stack, avoiding a temporary `String`.
        Str::new(ryu_js::Buffer::new().format(f64::from(value)))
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
