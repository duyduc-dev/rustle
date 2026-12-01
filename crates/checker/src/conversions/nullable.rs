//! `null`, `undefined`, and values that may be one of them.

use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Nothing, Type};

pub(crate) fn null(ty: Type) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::Null,
    }
}

/// Turns an `i32 | null` into a `number | null`, or the same with `undefined`.
pub(crate) fn widen_nullable(expr: typed::Expr, number: &Type) -> typed::Expr {
    let nothing = nothing_of(&expr.ty).expect("only for what may be nothing");
    typed::Expr {
        ty: Type::Nullable(Box::new(number.clone()), nothing),
        kind: typed::ExprKind::WidenNullable(Box::new(expr)),
    }
}

/// Turns a `T` into a `T | null` or a `T | undefined`.
pub(crate) fn wrap(expr: typed::Expr, nothing: Nothing) -> typed::Expr {
    typed::Expr {
        ty: Type::Nullable(Box::new(expr.ty.clone()), nothing),
        kind: typed::ExprKind::Wrap(Box::new(expr)),
    }
}

pub(crate) fn without_null(ty: &Type) -> &Type {
    match ty {
        Type::Nullable(inner, _) => inner,
        other => other,
    }
}

/// What a value of this type may be instead of one, if anything.
pub(crate) fn nothing_of(ty: &Type) -> Option<Nothing> {
    match ty {
        Type::Nullable(_, nothing) => Some(*nothing),
        _ => None,
    }
}

/// Which of the two is written here, if either.
pub(crate) fn nothing_written(expr: &ast::Expr) -> Option<Nothing> {
    match expr.kind {
        ExprKind::Null => Some(Nothing::Null),
        ExprKind::Undefined => Some(Nothing::Undefined),
        _ => None,
    }
}
