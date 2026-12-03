//! `toExponential` and `toPrecision`.

use super::Str;

/// The first `count` digits of a positive number and its power of ten, rounded
/// half up on the exact value, as JavaScript does.
fn digits(value: f64, count: usize) -> (Vec<u8>, i32) {
    // A double has at most 767 digits, so 800 give all of them.
    let text = format!("{value:.800e}");
    let (mantissa, power) = text.split_once('e').expect("an exponent");
    let mut power: i32 = power.parse().expect("a number");
    let all: Vec<u8> = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|d| d - b'0')
        .collect();
    let mut kept = all[..count].to_vec();
    if all[count] >= 5 {
        let mut at = count;
        loop {
            if at == 0 {
                kept.insert(0, 1);
                kept.pop();
                power += 1;
                break;
            }
            at -= 1;
            if kept[at] == 9 {
                kept[at] = 0;
            } else {
                kept[at] += 1;
                break;
            }
        }
    }
    (kept, power)
}

/// The shortest digits that read back as the same number.
fn shortest(value: f64) -> (Vec<u8>, i32) {
    let text = format!("{value:e}");
    let (mantissa, power) = text.split_once('e').expect("an exponent");
    let digits = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|d| d - b'0')
        .collect();
    (digits, power.parse().expect("a number"))
}

fn letters(digits: &[u8]) -> String {
    digits.iter().map(|&d| char::from(b'0' + d)).collect()
}

/// `1.23e+4`
fn exponent_form(negative: bool, digits: &[u8], power: i32) -> Str {
    let mut text = String::new();
    if negative {
        text.push('-');
    }
    text.push_str(&letters(&digits[..1]));
    if digits.len() > 1 {
        text.push('.');
        text.push_str(&letters(&digits[1..]));
    }
    text.push('e');
    text.push(if power < 0 { '-' } else { '+' });
    text.push_str(&power.abs().to_string());
    Str::from_ascii(&text)
}

impl Str {
    /// `value.toExponential()` and `value.toExponential(digits)`
    #[track_caller]
    pub fn to_exponential(value: f64, digits: Option<f64>) -> Str {
        let digits = digits.map(|d| if d.is_nan() { 0.0 } else { d.trunc() });
        if !value.is_finite() {
            return Str::from(value);
        }
        if let Some(d) = digits
            && !(0.0..=100.0).contains(&d)
        {
            panic!("toExponential() digits must be between 0 and 100");
        }
        let negative = value < 0.0;
        let magnitude = value.abs();
        let (found, power) = match (digits, magnitude == 0.0) {
            (Some(d), true) => (vec![0; d as usize + 1], 0),
            (None, true) => (vec![0], 0),
            (Some(d), false) => digits_of(magnitude, d as usize + 1),
            (None, false) => shortest(magnitude),
        };
        exponent_form(negative, &found, power)
    }

    /// `value.toPrecision(precision)`
    #[track_caller]
    pub fn to_precision(value: f64, precision: f64) -> Str {
        let precision = if precision.is_nan() {
            0.0
        } else {
            precision.trunc()
        };
        if !value.is_finite() {
            return Str::from(value);
        }
        if !(1.0..=100.0).contains(&precision) {
            panic!("toPrecision() precision must be between 1 and 100");
        }
        let count = precision as usize;
        let negative = value < 0.0;
        let magnitude = value.abs();
        let (found, power) = if magnitude == 0.0 {
            (vec![0; count], 0)
        } else {
            digits_of(magnitude, count)
        };
        if power < -6 || power >= count as i32 {
            return exponent_form(negative, &found, power);
        }
        let mut text = String::new();
        if negative {
            text.push('-');
        }
        if power >= 0 {
            let whole = power as usize + 1;
            text.push_str(&letters(&found[..whole]));
            if count > whole {
                text.push('.');
                text.push_str(&letters(&found[whole..]));
            }
        } else {
            text.push_str("0.");
            text.push_str(&"0".repeat((-power - 1) as usize));
            text.push_str(&letters(&found));
        }
        Str::from_ascii(&text)
    }
}

use digits as digits_of;
