//! Number and string literals.

use tsrs_checker::typed::{Expr, ExprKind};

/// The text of a string literal that can be written as a Rust literal.
pub(crate) fn literal_text(expr: &Expr) -> Option<String> {
    match &expr.kind {
        ExprKind::String(units) => String::from_utf16(units).ok(),
        _ => None,
    }
}

pub(crate) fn string_literal(units: &[u16]) -> String {
    match String::from_utf16(units) {
        // The debug format is a valid Rust string literal, escapes included.
        Ok(text) => format!("Str::new({text:?})"),
        // Unpaired surrogates cannot appear in a Rust string.
        Err(_) => {
            let units: Vec<String> = units.iter().map(|unit| format!("{unit:#06x}")).collect();
            format!("Str::from_units(vec![{}])", units.join(", "))
        }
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
