//! `toUpperCase` and `toLowerCase`.

use super::Str;
use super::string::SHORT;
use super::string_case_exceptions::is_unchanged;

impl Str {
    /// `s.toUpperCase()`
    pub fn to_upper_case(&self) -> Str {
        self.change_case(u8::to_ascii_uppercase, str::to_uppercase)
    }

    /// `s.toLowerCase()`
    pub fn to_lower_case(&self) -> Str {
        self.change_case(u8::to_ascii_lowercase, str::to_lowercase)
    }

    /// Changes plain ASCII text unit by unit with `ascii`. Anything else goes
    /// through `full`, which knows all of Unicode.
    // `fn(&u8) -> u8` is the type of a plain function.
    fn change_case(&self, ascii: fn(&u8) -> u8, full: fn(&str) -> String) -> Str {
        if !self.units().iter().all(|&unit| unit < 128) {
            return self.change_unicode_case(full);
        }
        let change = |unit: u16| u16::from(ascii(&(unit as u8)));
        let units = self.units();
        if units.len() <= SHORT {
            let mut short = [0; SHORT];
            for (changed, &unit) in short.iter_mut().zip(units) {
                *changed = change(unit);
            }
            return Str::from_slice(&short[..units.len()]);
        }
        Str::from_units(units.iter().map(|&unit| change(unit)).collect())
    }

    /// Applies Rust's case change to the text between unpaired surrogates, which
    /// have no case and are kept, and between the letters that V8 leaves alone.
    fn change_unicode_case(&self, change: fn(&str) -> String) -> Str {
        let mut units = Vec::with_capacity(self.units().len());
        let mut text = String::new();
        for decoded in char::decode_utf16(self.units().iter().copied()) {
            match decoded {
                Ok(c) if is_unchanged(c) => {
                    units.extend(change(&text).encode_utf16());
                    units.extend(c.encode_utf16(&mut [0; 2]).iter());
                    text.clear();
                }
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
