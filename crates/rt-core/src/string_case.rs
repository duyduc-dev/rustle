//! `toUpperCase` and `toLowerCase`.

use super::Str;

impl Str {
    /// `s.toUpperCase()`
    pub fn to_upper_case(&self) -> Str {
        self.change_case(str::to_uppercase)
    }

    /// `s.toLowerCase()`
    pub fn to_lower_case(&self) -> Str {
        self.change_case(str::to_lowercase)
    }

    /// Applies Rust's case change to the text between unpaired surrogates, which
    /// have no case and are kept.
    // `fn(&str) -> String` is the type of a plain function.
    fn change_case(&self, change: fn(&str) -> String) -> Str {
        let mut units = Vec::with_capacity(self.units().len());
        let mut text = String::new();
        for decoded in char::decode_utf16(self.units().iter().copied()) {
            match decoded {
                Ok(c) => text.push(c),
                Err(unpaired) => {
                    units.extend(change(&text).encode_utf16());
                    units.push(unpaired.unpaired_surrogate());
                    text.clear();
                }
            }
        }
        units.extend(change(&text).encode_utf16());
        Str::from_units(units)
    }
}
