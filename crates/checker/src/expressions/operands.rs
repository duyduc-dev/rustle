//! Checking the two sides of an operator.

use crate::expressions::is_constant;
use crate::narrow::both;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, ExprKind, Type};

/// Both sides of an operator. `None` for a side with an error.
pub(crate) type Sides = (Option<typed::Expr>, Option<typed::Expr>);

impl Checker {
    pub(crate) fn operands_of(
        &mut self,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
        expected: Option<&Type>,
    ) -> Sides {
        use BinaryOp::*;
        // Only the result of `+ - * %` has the type of its operands.
        let hint = match op {
            Add | Subtract | Multiply | Remainder => expected,
            _ => None,
        };
        match op {
            // Both sides become `number` anyway, so a literal must not adapt to
            // an `i32` neighbor: that would lose the sign of `-0`.
            Divide => (self.value(left, None), self.value(right, None)),
            And | Or => self.logical_operands(op, left, right),
            Equal | NotEqual
                if matches!(left.kind, ExprKind::String(_))
                    || matches!(right.kind, ExprKind::String(_)) =>
            {
                self.text_operands(left, right)
            }
            _ => self.operands(left, right, hint),
        }
    }

    /// The right side of `&&` and `||` runs only when the left side allows it,
    /// so it may rely on what that proves.
    fn logical_operands(&mut self, op: BinaryOp, left: &ast::Expr, right: &ast::Expr) -> Sides {
        let facts = self.facts(left);
        let checked_left = self.value(left, None);
        let before = self.narrowed.clone();
        let proved = if op == BinaryOp::And {
            facts.when_true
        } else {
            facts.when_false
        };
        self.narrowed = both(&before, &proved);
        let checked_right = self.value(right, None);
        self.narrowed = before;
        (checked_left, checked_right)
    }

    /// Types both sides of an operator. If one side is made of literals only, it
    /// is typed second, using the other side's type as its hint.
    pub(crate) fn operands(
        &mut self,
        left: &ast::Expr,
        right: &ast::Expr,
        hint: Option<&Type>,
    ) -> Sides {
        match (is_constant(left), is_constant(right)) {
            (true, false) => {
                let right = self.value(right, hint);
                let hint = right.as_ref().map(|r| r.ty.clone()).or(hint.cloned());
                (self.value(left, hint.as_ref()), right)
            }
            (false, true) => {
                let left = self.value(left, hint);
                let hint = left.as_ref().map(|l| l.ty.clone()).or(hint.cloned());
                (left, self.value(right, hint.as_ref()))
            }
            _ => (self.value(left, hint), self.value(right, hint)),
        }
    }
}
