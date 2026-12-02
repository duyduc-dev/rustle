//! Reading numbers from text: `Number`, `parseFloat` and `parseInt`, by the
//! rules of JS.

use super::Str;
use super::before_space;

/// A digit's value in a base of up to 36, if it is one.
fn digit(unit: u16) -> Option<u32> {
    char::from_u32(u32::from(unit))?.to_digit(36)
}

impl Str {
    /// `Number(s)`: the whole text, spaces around it aside, must be a number. No
    /// text at all is 0.
    pub fn to_number(&self) -> f64 {
        let units = before_space(self.after_space());
        if units.is_empty() {
            return 0.0;
        }
        // `0x1F`, `0o17` and `0b11`, which have no sign.
        if let [48, marker, digits @ ..] = units {
            let radix = match digit(*marker) {
                Some(33) => 16, // x
                Some(24) => 8,  // o
                Some(11) => 2,  // b
                _ => 0,
            };
            if radix != 0 {
                let valid = |&unit: &u16| digit(unit).is_some_and(|value| value < radix);
                if digits.is_empty() || !digits.iter().all(valid) {
                    return f64::NAN;
                }
                return integer(digits, radix);
            }
        }
        match decimal_prefix(units) {
            (value, length) if length == units.len() => value,
            _ => f64::NAN,
        }
    }

    /// `parseFloat(s)`: the number the text starts with.
    pub fn parse_float(&self) -> f64 {
        decimal_prefix(self.after_space()).0
    }

    /// `parseInt(s, radix)`: the whole number the text starts with. A radix of 0
    /// stands for 10, or 16 after `0x`.
    pub fn parse_int(&self, radix: impl Into<f64>) -> f64 {
        let mut units = self.after_space();
        let negative = units.first() == Some(&u16::from(b'-'));
        if negative || units.first() == Some(&u16::from(b'+')) {
            units = &units[1..];
        }
        let mut radix = to_int32(radix.into());
        if (radix == 0 || radix == 16)
            && let [48, marker, rest @ ..] = units
            && digit(*marker) == Some(33)
        {
            units = rest;
            radix = 16;
        }
        if radix == 0 {
            radix = 10;
        }
        if !(2..=36).contains(&radix) {
            return f64::NAN;
        }
        let radix = radix as u32;
        let valid = |&unit: &u16| digit(unit).is_some_and(|value| value < radix);
        let length = units.iter().position(|unit| !valid(unit));
        let digits = &units[..length.unwrap_or(units.len())];
        if digits.is_empty() {
            return f64::NAN;
        }
        let value = integer(digits, radix);
        // `-0` stays `-0`.
        if negative { -value } else { value }
    }
}

/// A radix as JS reads it: a whole number, wrapped around to 32 bits.
fn to_int32(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    value.trunc().rem_euclid(4294967296.0) as u32 as i32
}

/// The decimal number at the start of `units`, and how many units it takes: `NaN`
/// and 0 if there is none.
fn decimal_prefix(units: &[u16]) -> (f64, usize) {
    let at = |position: usize| units.get(position).map_or(0, |&unit| unit);
    let is = |position: usize, byte: u8| at(position) == u16::from(byte);
    let digits_from = |mut position: usize| {
        while (u16::from(b'0')..=u16::from(b'9')).contains(&at(position)) {
            position += 1;
        }
        position
    };
    let signed = usize::from(is(0, b'+') || is(0, b'-'));
    const INFINITY: &str = "Infinity";
    let end = signed + INFINITY.len();
    let named = units.get(signed..end);
    if named.is_some_and(|units| units.iter().copied().eq(INFINITY.encode_utf16())) {
        let sign = if is(0, b'-') { -1.0 } else { 1.0 };
        return (sign * f64::INFINITY, end);
    }
    let mut end = digits_from(signed);
    let mut digits = end - signed;
    if is(end, b'.') {
        let after = digits_from(end + 1);
        digits += after - end - 1;
        end = after;
    }
    if digits == 0 {
        return (f64::NAN, 0);
    }
    // An exponent counts only if it has digits.
    if is(end, b'e') || is(end, b'E') {
        let sign = usize::from(is(end + 1, b'+') || is(end + 1, b'-'));
        let after = digits_from(end + 1 + sign);
        if after > end + 1 + sign {
            end = after;
        }
    }
    (read_decimal(&units[..end]), end)
}

/// The value of text known to be a decimal number, all ASCII. Rust rounds to the
/// nearest number, as JS does.
fn read_decimal(units: &[u16]) -> f64 {
    // Short texts, the usual ones, are copied to the stack: no memory allocation.
    let mut buffer = [0u8; 64];
    let read = |bytes: &[u8]| std::str::from_utf8(bytes).ok()?.parse().ok();
    let value = match buffer.get_mut(..units.len()) {
        Some(bytes) => {
            for (byte, &unit) in bytes.iter_mut().zip(units) {
                *byte = unit as u8;
            }
            read(bytes)
        }
        None => {
            let bytes: Vec<u8> = units.iter().map(|&unit| unit as u8).collect();
            read(&bytes)
        }
    };
    value.unwrap_or(f64::NAN)
}

/// The value of digits, all valid in this radix, rounded as JS engines round it.
fn integer(digits: &[u16], radix: u32) -> f64 {
    let values = digits.iter().filter_map(|&unit| digit(unit));
    if radix == 10 {
        return read_decimal(digits);
    }
    if radix.is_power_of_two() {
        return binary_integer(values, radix.trailing_zeros());
    }
    // V8's way: digits are gathered in groups that fit 32 bits, which rounds
    // only between the groups.
    let mut number = 0.0;
    let (mut part, mut multiplier) = (0u32, 1u32);
    for value in values {
        if multiplier * radix > u32::MAX / 36 {
            number = number * f64::from(multiplier) + f64::from(part);
            (part, multiplier) = (0, 1);
        }
        part = part * radix + value;
        multiplier *= radix;
    }
    number * f64::from(multiplier) + f64::from(part)
}

/// Digits of `bits` binary digits each, rounded to the nearest number.
fn binary_integer(values: impl Iterator<Item = u32>, bits: u32) -> f64 {
    let mut value: u128 = 0;
    let mut exponent: i32 = 0;
    for digit in values {
        if value >> (127 - bits) == 0 {
            value = (value << bits) | u128::from(digit);
        } else {
            // Far below what a number can hold: only whether it is zero matters.
            exponent = exponent.saturating_add(bits as i32);
            value |= u128::from(digit != 0);
        }
    }
    value as f64 * 2f64.powi(exponent)
}
