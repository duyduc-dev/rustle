//! `Number`, `parseInt`, `toFixed` and the like.

use crate::generator::Generator;
use crate::math_helpers::{IS_INTEGER, IS_SAFE_INTEGER};
use crate::needs::Need;
use tsrs_checker::typed::{Expr, NumberFn, Type};

impl Generator {
    pub(crate) fn number_op_text(&mut self, func: NumberFn, args: &[Expr]) -> String {
        use NumberFn::*;
        match (func, args) {
            (Convert, [value]) if value.ty == Type::Boolean => {
                format!("f64::from(u8::from({}))", self.whole(value))
            }
            (Convert, [text]) => format!("{}.to_number()", self.borrowed(text)),
            (ParseFloat, [text]) => format!("{}.parse_float()", self.borrowed(text)),
            (ParseInt, [text, radix @ ..]) => {
                let text = self.borrowed(text);
                // A radix of 0 means that the text decides.
                let radix = match radix {
                    [radix] => self.whole(radix),
                    _ => "0.0".to_string(),
                };
                format!("{text}.parse_int({radix})")
            }
            (ToFixed, [value, digits @ ..]) => {
                self.need(Need::Str);
                let value = self.whole(value);
                let digits = match digits {
                    [digits] => self.whole(digits),
                    _ => "0.0".to_string(),
                };
                format!("Str::to_fixed({value}, {digits})")
            }
            (ToLocale, [value, locale @ ..]) => {
                self.need(Need::JsRuntime);
                let locale = match locale {
                    [locale] => format!("Some({})", self.lent(locale)),
                    _ => "None".to_string(),
                };
                format!("__js::number_locale({}, {locale})", self.whole(value))
            }
            (ToRadix, [value, radix]) => {
                self.need(Need::Str);
                format!(
                    "Str::to_radix({}, {})",
                    self.whole(value),
                    self.whole(radix)
                )
            }
            (ToExponential, [value, digits @ ..]) => {
                self.need(Need::Str);
                let digits = match digits {
                    [digits] => format!("Some({})", self.whole(digits)),
                    _ => "None".to_string(),
                };
                format!("Str::to_exponential({}, {digits})", self.whole(value))
            }
            (ToPrecision, [value, digits]) => {
                self.need(Need::Str);
                format!(
                    "Str::to_precision({}, {})",
                    self.whole(value),
                    self.whole(digits)
                )
            }
            (Filled, [length, value]) => {
                self.need(Need::Array);
                format!(
                    "Array::filled({}, {})",
                    self.whole(length),
                    self.whole(value)
                )
            }
            (IsNaN, [value]) => format!("f64::is_nan({})", self.whole(value)),
            (IsFinite, [value]) => format!("f64::is_finite({})", self.whole(value)),
            (IsInteger, [value]) => {
                self.math_helpers.insert(IS_INTEGER);
                format!("__is_integer({})", self.whole(value))
            }
            (IsSafeInteger, [value]) => {
                self.math_helpers.insert(IS_INTEGER);
                self.math_helpers.insert(IS_SAFE_INTEGER);
                format!("__is_safe_integer({})", self.whole(value))
            }
            (Range, [length]) => {
                self.need(Need::Array);
                format!("Array::range({})", self.whole(length))
            }
            (EncodeUriComponent | DecodeUriComponent | EncodeUri | DecodeUri, [text]) => {
                self.need(Need::JsRuntime);
                let name = func.name();
                let call = format!("__js::uri_function(\"{name}\", &{})", self.borrowed(text));
                // A malformed text is a `URIError`, which can be caught.
                self.escaping(call)
            }
            (FromCharCode, codes) => {
                self.need(Need::Str);
                let codes: Vec<String> = codes.iter().map(|code| self.whole(code)).collect();
                format!("Str::from_char_codes(&[{}])", codes.join(", "))
            }
            (MaxSafeInteger, _) => "9007199254740991.0".to_string(),
            (MinSafeInteger, _) => "-9007199254740991.0".to_string(),
            (Epsilon, _) => "f64::EPSILON".to_string(),
            (MaxValue, _) => "f64::MAX".to_string(),
            // The smallest number above zero: JavaScript's `5e-324`.
            (MinValue, _) => "f64::from_bits(1)".to_string(),
            (NotANumber, _) => "f64::NAN".to_string(),
            (PositiveInfinity, _) => "f64::INFINITY".to_string(),
            (NegativeInfinity, _) => "f64::NEG_INFINITY".to_string(),
            _ => unreachable!("the checker counts the arguments"),
        }
    }
}
