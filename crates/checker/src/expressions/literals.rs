//! Number literals, whose type depends on their use.

use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, ExprKind, Type, UnaryOp};

/// Made of literals and `+ - * %` only, so it can become either number type.
pub(crate) fn is_constant(expr: &ast::Expr) -> bool {
    match &expr.kind {
        ExprKind::Number(_) => true,
        ExprKind::Unary {
            op: UnaryOp::Negate,
            operand,
        } => is_constant(operand),
        ExprKind::Binary { op, left, right } => {
            matches!(
                op,
                BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply | BinaryOp::Remainder
            ) && is_constant(left)
                && is_constant(right)
        }
        _ => false,
    }
}

/// The value of `7` or `-7`.
pub(crate) fn literal(expr: &ast::Expr) -> Option<f64> {
    match &expr.kind {
        ExprKind::Number(value) => Some(*value),
        ExprKind::Unary {
            op: UnaryOp::Negate,
            operand,
        } => match operand.kind {
            ExprKind::Number(value) => Some(-value),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn fits_i32(value: f64) -> bool {
    value.fract() == 0.0 && value >= f64::from(i32::MIN) && value <= f64::from(i32::MAX)
}

pub(crate) fn number_literal(value: f64, expected: Option<&Type>) -> typed::Expr {
    if expected == Some(&Type::I32) && fits_i32(value) {
        typed::Expr {
            ty: Type::I32,
            kind: typed::ExprKind::Integer(value as i32),
        }
    } else {
        typed::Expr {
            ty: Type::Number,
            kind: typed::ExprKind::Number(value),
        }
    }
}
