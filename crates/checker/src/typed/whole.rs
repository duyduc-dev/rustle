//! Which values are whole numbers by the way they are written.

use crate::typed::{BinaryOp, Expr, ExprKind, Type};

impl Expr {
    /// Can this be computed with integers, giving exactly the `number` that it
    /// stands for? True of whole literals, `i32` values, counters, and those
    /// plus or minus a whole literal.
    pub fn is_whole(&self) -> bool {
        match &self.kind {
            ExprKind::Number(_) => self.whole_literal().is_some(),
            ExprKind::Widen(inner) => inner.ty == Type::I32,
            ExprKind::Counter(_) => true,
            ExprKind::Binary {
                op: BinaryOp::Add | BinaryOp::Subtract,
                left,
                right,
            } => left.is_whole() && right.whole_literal().is_some(),
            _ => false,
        }
    }

    /// The value of a `number` literal that is a whole number within `i32`, and
    /// not `-0`.
    pub fn whole_literal(&self) -> Option<i64> {
        let ExprKind::Number(value) = self.kind else {
            return None;
        };
        let whole = value.fract() == 0.0 && value.abs() <= f64::from(i32::MAX);
        let negative_zero = value == 0.0 && value.is_sign_negative();
        (whole && !negative_zero).then_some(value as i64)
    }
}
