//! `null` and values that may be null.

use crate::typed;
use tsrs_frontend::ast::Type;

pub(crate) fn null(ty: Type) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::Null,
    }
}

/// Turns an `i32 | null` into a `number | null`.
pub(crate) fn widen_nullable(expr: typed::Expr, number: &Type) -> typed::Expr {
    typed::Expr {
        ty: Type::Nullable(Box::new(number.clone())),
        kind: typed::ExprKind::WidenNullable(Box::new(expr)),
    }
}

/// Turns a `T` into a `T | null`.
pub(crate) fn wrap(expr: typed::Expr) -> typed::Expr {
    typed::Expr {
        ty: Type::Nullable(Box::new(expr.ty.clone())),
        kind: typed::ExprKind::Wrap(Box::new(expr)),
    }
}

pub(crate) fn without_null(ty: &Type) -> &Type {
    match ty {
        Type::Nullable(inner) => inner,
        other => other,
    }
}
