//! `toFixed`.

use super::Str;

impl Str {
    /// `value.toFixed(digits)`
    #[track_caller]
    pub fn to_fixed(value: f64, digits: impl Into<f64>) -> Str {
        let digits = digits.into();
        let digits = if digits.is_nan() { 0.0 } else { digits.trunc() };
        if !(0.0..=100.0).contains(&digits) {
            panic!("toFixed() digits must be between 0 and 100");
        }
        // Very large numbers are written as usual, with an exponent.
        if value.abs() >= 1e21 {
            return Str::from(value);
        }
        Str::from_ascii(ryu_js::Buffer::new().format_to_fixed(value, digits as u8))
    }
}
