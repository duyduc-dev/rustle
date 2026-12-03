//! `toString(radix)`, as V8 writes it.

use super::Str;

const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

impl Str {
    /// `value.toString(radix)`
    #[track_caller]
    pub fn to_radix(value: f64, radix: impl Into<f64>) -> Str {
        let radix = radix.into();
        let radix = if radix.is_nan() { 0.0 } else { radix.trunc() };
        if !(2.0..=36.0).contains(&radix) {
            panic!("toString() radix must be between 2 and 36");
        }
        let radix = radix as u32;
        if radix == 10 || !value.is_finite() || value == 0.0 {
            return Str::from(value);
        }
        // V8 chooses the digits of a huge number by a rule that is not the exact
        // one, except when the radix is a power of two.
        if value.abs() >= 9007199254740992.0 && !radix.is_power_of_two() {
            panic!("toString() of a number from 2^53 up needs a radix of 2, 4, 8, 16 or 32");
        }
        Str::from_ascii(&radix_text(value, radix))
    }
}

/// The next double above a positive one.
fn next_up(value: f64) -> f64 {
    f64::from_bits(value.to_bits() + 1)
}

fn radix_text(value: f64, radix: u32) -> String {
    let negative = value < 0.0;
    let value = value.abs();
    let mut integer = value.floor();
    let mut fraction = value - integer;
    let base = f64::from(radix);
    let mut digits: Vec<u8> = Vec::new();
    // How far apart the neighbours are decides how many digits mean something.
    let mut delta = (0.5 * (next_up(value) - value)).max(next_up(0.0));
    if fraction >= delta {
        loop {
            fraction *= base;
            delta *= base;
            let digit = fraction as u32;
            digits.push(digit as u8);
            fraction -= f64::from(digit);
            if (fraction > 0.5 || (fraction == 0.5 && digit & 1 == 1)) && fraction + delta > 1.0 {
                // Round up, carrying into the digits before.
                loop {
                    match digits.pop() {
                        None => {
                            integer += 1.0;
                            break;
                        }
                        Some(last) if u32::from(last) + 1 < radix => {
                            digits.push(last + 1);
                            break;
                        }
                        Some(_) => {}
                    }
                }
                break;
            }
            if fraction < delta {
                break;
            }
        }
    }
    let mut whole: Vec<u8> = Vec::new();
    loop {
        let rest = integer % base;
        whole.push(rest as u8);
        integer = (integer - rest) / base;
        if integer <= 0.0 {
            break;
        }
    }
    let mut text = String::new();
    if negative {
        text.push('-');
    }
    text.extend(whole.iter().rev().map(|&d| DIGITS[usize::from(d)] as char));
    if !digits.is_empty() {
        text.push('.');
        text.extend(digits.iter().map(|&d| DIGITS[usize::from(d)] as char));
    }
    text
}
