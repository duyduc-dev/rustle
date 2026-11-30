//! Small questions about operators and numbers.

use crate::conversions::converted;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, Type};

/// `current op value`, for a narrowed `current`, as a value of the variable's
/// declared type.
pub(crate) fn updated(
    current: typed::Expr,
    declared: &Type,
    op: ast::AssignOp,
    value: typed::Expr,
) -> typed::Expr {
    let ty = current.ty.clone();
    let kind = if ty == Type::String {
        typed::ExprKind::Concat(vec![current, value])
    } else {
        let op = match op {
            ast::AssignOp::Subtract => BinaryOp::Subtract,
            ast::AssignOp::Multiply => BinaryOp::Multiply,
            ast::AssignOp::Divide => BinaryOp::Divide,
            ast::AssignOp::Remainder => BinaryOp::Remainder,
            ast::AssignOp::Add | ast::AssignOp::Set => BinaryOp::Add,
        };
        typed::ExprKind::Binary {
            op,
            left: Box::new(current),
            right: Box::new(value),
        }
    };
    converted(typed::Expr { ty, kind }, declared)
}

pub(crate) fn is_numeric(ty: &Type) -> bool {
    matches!(ty, Type::Number | Type::I32)
}

pub(crate) fn symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Remainder => "%",
        BinaryOp::Equal => "===",
        BinaryOp::NotEqual => "!==",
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
