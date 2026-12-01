//! Inputs, which are also elements.

use crate::conversions::without_null;
use crate::typed;
use tsrs_frontend::ast::Type;

/// Can this value be used as the target only because an input is an element?
pub(crate) fn is_input_for(from: &Type, target: &Type) -> bool {
    match target {
        Type::Element => *from == Type::Input,
        Type::Nullable(inner, nothing) => {
            **inner == Type::Element
                && matches!(from, Type::Nullable(held, other)
                    if **held == Type::Input && other == nothing)
        }
        _ => false,
    }
}

/// An element or input, possibly `null`.
pub(crate) fn is_element(ty: &Type) -> bool {
    matches!(without_null(ty), Type::Element | Type::Input)
}

/// The same value, seen as an element and not as an input.
pub(crate) fn as_element(expr: typed::Expr) -> typed::Expr {
    let ty = match &expr.ty {
        Type::Nullable(_, nothing) => Type::Nullable(Box::new(Type::Element), *nothing),
        _ => Type::Element,
    };
    typed::Expr { ty, ..expr }
}
