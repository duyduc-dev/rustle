//! Where parentheses are needed.

use crate::types::{is_function, is_object};
use tsrs_checker::typed::{BinaryOp, Expr, ExprKind, Type, UnaryOp};

pub(crate) const COMPARISON: u8 = 3;

pub(crate) const UNARY: u8 = 10;

pub(crate) const ATOM: u8 = 11;

/// Higher binds tighter. These are Rust's rules, which differ from JS: Rust puts
/// all comparison operators on one level.
pub(crate) fn binary_precedence(op: BinaryOp) -> u8 {
    match op {
        BinaryOp::Or => 1,
        BinaryOp::And => 2,
        BinaryOp::Equal
        | BinaryOp::NotEqual
        | BinaryOp::Less
        | BinaryOp::LessEqual
        | BinaryOp::Greater
        | BinaryOp::GreaterEqual => COMPARISON,
        BinaryOp::BitOr => 4,
        BinaryOp::BitXor => 5,
        BinaryOp::BitAnd => 6,
        // Written as calls.
        BinaryOp::ShiftLeft | BinaryOp::ShiftRight | BinaryOp::ShiftRightUnsigned => ATOM,
        BinaryOp::Add | BinaryOp::Subtract => 8,
        BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Remainder => 9,
    }
}

/// A literal other than zero. A division with one on either side is safe from
/// the compiler bug described at `DIV`.
pub(crate) fn is_nonzero_literal(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Number(value) => *value != 0.0,
        ExprKind::Unary {
            op: UnaryOp::Negate,
            operand,
        } => is_nonzero_literal(operand),
        _ => false,
    }
}

pub(crate) fn precedence(expr: &Expr) -> u8 {
    match &expr.kind {
        // Written as a call to `__rem`.
        ExprKind::Binary {
            op: BinaryOp::Remainder,
            left,
            ..
        } if left.ty == Type::Number => ATOM,
        // Written as a call to `Rc::ptr_eq`, negated for `!==`.
        ExprKind::Binary { op, left, .. } if is_object(&left.ty) || is_function(&left.ty) => {
            if *op == BinaryOp::NotEqual {
                UNARY
            } else {
                ATOM
            }
        }
        ExprKind::Binary {
            op: BinaryOp::Divide,
            left,
            right,
        } if !is_nonzero_literal(left) && !is_nonzero_literal(right) => ATOM,
        ExprKind::Binary { op, .. } => binary_precedence(*op),
        ExprKind::Unary { .. } => UNARY,
        ExprKind::IsType { negated: true, .. } => UNARY,
        // A negative literal starts with an operator.
        ExprKind::Integer(value) if *value < 0 => UNARY,
        ExprKind::Number(value) if value.is_sign_negative() => UNARY,
        ExprKind::Number(_)
        | ExprKind::Integer(_)
        | ExprKind::Boolean(_)
        | ExprKind::Variable(_)
        | ExprKind::Counter(_)
        // Written in parentheses wherever it might need them.
        | ExprKind::Truthy(_)
        // A block.
        | ExprKind::Or { .. }
        | ExprKind::SharedVariable(_)
        | ExprKind::Global(_)
        | ExprKind::Arrow(_)
        | ExprKind::Dom { .. }
        | ExprKind::FunctionRef(_)
        | ExprKind::Apply { .. }
        | ExprKind::ArrayCall { .. }
        | ExprKind::Call { .. }
        | ExprKind::Widen(_)
        | ExprKind::ToI32(_)
        | ExprKind::String(_)
        | ExprKind::Concat(_)
        | ExprKind::ToStr(_)
        | ExprKind::Length(_)
        | ExprKind::CharAt { .. }
        | ExprKind::Slice { .. }
        | ExprKind::ArrayLiteral(_)
        | ExprKind::TupleLiteral(_)
        | ExprKind::TupleItem { .. }
        | ExprKind::ElementAt { .. }
        | ExprKind::Push { .. }
        | ExprKind::Pop(_)
        | ExprKind::Shift(_)
        | ExprKind::Unshift { .. }
        | ExprKind::This
        | ExprKind::ObjectLiteral { .. }
        | ExprKind::SpreadObject { .. }
        | ExprKind::Absent
        | ExprKind::Spread(_)
        | ExprKind::Field { .. }
        | ExprKind::New { .. }
        | ExprKind::MethodCall { .. }
        | ExprKind::Present(_)
        | ExprKind::NewWeak(_)
        | ExprKind::NewError { .. }
        | ExprKind::ErrorFrom(_)
        | ExprKind::NewRegExp { .. }
        | ExprKind::Effect { .. }
        | ExprKind::NewDate(_)
        | ExprKind::NewDateParts(_)
        | ExprKind::DateStatic { .. }
        | ExprKind::DateNow
        | ExprKind::DateGet { .. }
        | ExprKind::DateSet { .. }
        | ExprKind::RegExpTest { .. }
        | ExprKind::RegExpProperty { .. }
        | ExprKind::RegExpSetLastIndex { .. }
        | ExprKind::ErrorPart { .. }
        | ExprKind::InstanceOf { .. }
        | ExprKind::IsInstance { .. }
        | ExprKind::Downcast(_)
        | ExprKind::EnumName { .. }
        | ExprKind::DerefWeak(_)
        | ExprKind::Null
        | ExprKind::Wrap(_)
        | ExprKind::Unwrap(_)
        | ExprKind::WidenNullable(_)
        | ExprKind::IsNull { .. }
        | ExprKind::IsNullValue { .. }
        | ExprKind::Convert(_)
        | ExprKind::Upcast(_)
        | ExprKind::Kind(_)
        | ExprKind::SharedField { .. }
        | ExprKind::IsType { .. }
        | ExprKind::Coalesce { .. }
        | ExprKind::Conditional { .. }
        | ExprKind::Math { .. }
        | ExprKind::NumberOp { .. }
        | ExprKind::StringCall { .. }
        | ExprKind::ListCall { .. }
        | ExprKind::Console { .. }
        | ExprKind::NewCollection(_)
        | ExprKind::CollectionCall { .. }
        | ExprKind::Optional { .. } => ATOM,
    }
}
