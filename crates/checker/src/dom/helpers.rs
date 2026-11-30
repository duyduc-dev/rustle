//! Building operations on the page.

use crate::typed;
use crate::typed::DomOp;
use tsrs_frontend::ast::{self, ExprKind, Type};

pub(crate) fn dom(op: DomOp, ty: Type, args: Vec<typed::Expr>) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::Dom { op, args },
    }
}

/// The text of a string literal, if the expression is one.
pub(crate) fn literal(expr: &ast::Expr) -> Option<String> {
    match &expr.kind {
        ExprKind::String(units) => String::from_utf16(units).ok(),
        _ => None,
    }
}
