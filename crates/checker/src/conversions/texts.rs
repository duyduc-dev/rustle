//! Types made of literal texts, which are strings in Rust. So using one as a
//! `string` changes only what the checker calls it.

use crate::conversions::nothing_of;
use crate::conversions::without_null;
use crate::typed;
use tsrs_frontend::ast::Type;

/// Is every `from` also a `to`, and the same in Rust? For literal texts only.
pub(crate) fn is_wider_text(from: &Type, to: &Type) -> bool {
    match (from, to) {
        (Type::Text(_), Type::String) => true,
        (Type::Text(few), Type::Text(more)) => few.iter().all(|text| more.contains(text)),
        (Type::Nullable(from, one), Type::Nullable(to, other)) => {
            one == other && is_wider_text(from, to)
        }
        _ => false,
    }
}

/// `expr` as a value of `ty`, which is the same in Rust.
pub(crate) fn retyped(mut expr: typed::Expr, ty: &Type) -> typed::Expr {
    expr.ty = ty.clone();
    expr
}

/// `expr` as a `string` or `string | null`, if it is made of literal texts.
pub(crate) fn widen_text(expr: typed::Expr) -> typed::Expr {
    match &expr.ty {
        Type::Text(_) => retyped(expr, &Type::String),
        Type::Nullable(inner, nothing) if matches!(**inner, Type::Text(_)) => {
            let ty = Type::Nullable(Box::new(Type::String), *nothing);
            retyped(expr, &ty)
        }
        _ => expr,
    }
}

/// Is a value wanted for a place that takes only some texts?
pub(crate) fn wants_text(expected: Option<&Type>) -> bool {
    expected.is_some_and(|ty| matches!(without_null(ty), Type::Text(_)))
}

/// The left side of `??` where a value of type `wanted` may be needed: as the
/// texts wanted if it is some of them, and as a `string` if no texts are asked
/// for.
pub(crate) fn text_for(left: typed::Expr, wanted: Option<&Type>) -> typed::Expr {
    let Some(wanted) = wanted.filter(|ty| wants_text(Some(ty))) else {
        return widen_text(left);
    };
    let Some(nothing) = nothing_of(&left.ty) else {
        return left;
    };
    let nullable = Type::Nullable(Box::new(without_null(wanted).clone()), nothing);
    if is_wider_text(&left.ty, &nullable) {
        retyped(left, &nullable)
    } else {
        left
    }
}
