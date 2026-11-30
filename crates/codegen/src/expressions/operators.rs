//! Binary operators.

use tsrs_checker::typed::{AssignOp, BinaryOp, Expr, ExprKind, Type};

/// The operator inside a compound assignment: `+` for `+=`.
pub(crate) fn binary_op(op: AssignOp) -> Option<BinaryOp> {
    match op {
        AssignOp::Set => None,
        AssignOp::Add => Some(BinaryOp::Add),
        AssignOp::Subtract => Some(BinaryOp::Subtract),
        AssignOp::Multiply => Some(BinaryOp::Multiply),
        AssignOp::Divide => Some(BinaryOp::Divide),
        AssignOp::Remainder => Some(BinaryOp::Remainder),
    }
}

/// `old op value`. On strings, `+` joins text.
pub(crate) fn combine(op: BinaryOp, old: Expr, value: Expr) -> Expr {
    Expr {
        ty: old.ty.clone(),
        kind: if old.ty == Type::String {
            ExprKind::Concat(vec![old, value])
        } else {
            ExprKind::Binary {
                op,
                left: Box::new(old),
                right: Box::new(value),
            }
        },
    }
}

pub(crate) fn symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Remainder => "%",
        BinaryOp::Equal => "==",
        BinaryOp::NotEqual => "!=",
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
        BinaryOp::BitAnd => "&",
        BinaryOp::BitOr => "|",
        BinaryOp::BitXor => "^",
        BinaryOp::ShiftLeft => "<<",
        BinaryOp::ShiftRight => ">>",
        BinaryOp::ShiftRightUnsigned => ">>>",
    }
}
