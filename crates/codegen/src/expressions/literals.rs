//! Number and string literals.

use crate::generator::Generator;
use tsrs_checker::typed::{Expr, ExprKind};

/// How many code units the runtime's `Str` holds without allocating memory
/// (`SHORT` in `rt-core`).
const SHORT_TEXT: usize = 7;

/// The text of a string literal that can be written as a Rust literal.
pub(crate) fn literal_text(expr: &Expr) -> Option<String> {
    match &expr.kind {
        ExprKind::String(units) => String::from_utf16(units).ok(),
        _ => None,
    }
}

impl Generator {
    /// A string literal. A short one needs no memory, and is made where it
    /// stands. A longer one is kept after its first use, under a number that
    /// equal literals share.
    pub(crate) fn string_literal(&mut self, units: &[u16]) -> String {
        match String::from_utf16(units) {
            // The debug format is a valid Rust string literal, escapes included.
            Ok(text) if units.len() <= SHORT_TEXT && text.is_ascii() => {
                format!("Str::ascii({text:?})")
            }
            Ok(text) if units.len() <= SHORT_TEXT => format!("Str::new({text:?})"),
            Ok(text) => {
                let number = self.literal_number(units);
                format!("Str::literal({number}, {text:?})")
            }
            // Unpaired surrogates cannot appear in a Rust string.
            Err(_) => {
                let number = self.literal_number(units);
                let units: Vec<String> = units.iter().map(|unit| format!("{unit:#06x}")).collect();
                format!("Str::literal_units({number}, &[{}])", units.join(", "))
            }
        }
    }

    fn literal_number(&mut self, units: &[u16]) -> usize {
        let next = self.literals.len();
        *self.literals.entry(units.to_vec()).or_insert(next)
    }
}

/// Every `number` is an `f64`, so literals need a decimal point: `2.0`.
pub(crate) fn number(value: f64) -> String {
    if value.is_infinite() {
        // A literal too large for f64, such as 1e999.
        "f64::INFINITY".to_string()
    } else {
        // The debug format always includes a `.0` or an exponent.
        format!("{value:?}")
    }
}
