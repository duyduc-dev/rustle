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

/// Turns a `T` into a `T | null` or a `T | undefined`, or into a
/// `T | null | undefined` (an `Option` inside an `Option`).
pub(crate) fn wrap(expr: typed::Expr, nothing: Nothing) -> typed::Expr {
    if nothing == Nothing::Both {
        let inner = wrap(expr, Nothing::Null);
        return typed::Expr {
            ty: Type::Nullable(Box::new(without_null(&inner.ty).clone()), Nothing::Both),
            kind: typed::ExprKind::Wrap(Box::new(inner)),
        };
    }
    typed::Expr {
        ty: Type::Nullable(Box::new(expr.ty.clone()), nothing),
        kind: typed::ExprKind::Wrap(Box::new(expr)),
    }
}

/// Does a place that may be `nothing` take the `written` one?
pub(crate) fn takes(nothing: Nothing, written: Nothing) -> bool {
    nothing == written || nothing == Nothing::Both
}

/// The `null` or `undefined` that was written, for a place of type `target`.
pub(crate) fn nothing_for(target: &Type, written: Nothing) -> typed::Expr {
    if nothing_of(target) == Some(Nothing::Both) && written == Nothing::Null {
        // `Some(None)`: there, and empty.
        let inner = without_null(target).clone();
        let empty = null(Type::Nullable(Box::new(inner), Nothing::Null));
        return typed::Expr {
            ty: target.clone(),
            kind: typed::ExprKind::Wrap(Box::new(empty)),
        };
    }
    null(target.clone())
}

/// A `T | null | undefined` seen as a `T | undefined`, for what treats both
/// alike (`??`, `?.`, `||`). Other types stay as they are.
pub(crate) fn collapse(expr: typed::Expr) -> typed::Expr {
    match &expr.ty {
        Type::Nullable(inner, Nothing::Both) => typed::Expr {
            ty: Type::Nullable(inner.clone(), Nothing::Undefined),
            kind: typed::ExprKind::Convert(Box::new(expr)),
        },
        _ => expr,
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
