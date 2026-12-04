//! Giving an already checked value a wider type.

use crate::conversions::{as_element, to_number, widen_nullable, wrap};
use crate::typed;
use tsrs_frontend::ast::Type;

/// `value` as a `target`, which must be a wider type: `number` for an `i32`,
/// `T | null` for a `T`, an element for an input.
pub(crate) fn fitted(value: typed::Expr, target: &Type) -> typed::Expr {
    // A call of a function that never returns fits any type.
    if value.ty == *target || value.ty == Type::Never {
        return value;
    }
    match target {
        Type::Nullable(inner, nothing) => match &value.ty {
            Type::Nullable(held, _) if **held == Type::I32 => widen_nullable(value, inner),
            Type::Nullable(..) => as_element(value),
            _ => wrap(fitted(value, inner), *nothing),
        },
        Type::Number => to_number(value),
        Type::Element => as_element(value),
        _ => value,
    }
}
