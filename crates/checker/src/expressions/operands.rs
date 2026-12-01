//! Checking the two sides of an operator.

use crate::conversions::wants_text;
use crate::conversions::widen_text;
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
            _ => self.operands(left, right, hint, matches!(op, Equal | NotEqual)),
        }
    }

    /// One side of an operator. A comparison for equality may also take what is
    /// `null` or `undefined`, and judges that itself.
    fn side(
        &mut self,
        expr: &ast::Expr,
        hint: Option<&Type>,
        compared: bool,
    ) -> Option<typed::Expr> {
        if !compared {
            return self.value(expr, hint);
        }
        let checked = self.either(expr, hint)?;
        Some(if wants_text(hint) {
            checked
        } else {
            widen_text(checked)
        })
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
        compared: bool,
    ) -> Sides {
        match (is_constant(left), is_constant(right)) {
            (true, false) => {
                let right = self.side(right, hint, compared);
                let hint = right.as_ref().map(|r| r.ty.clone()).or(hint.cloned());
                (self.side(left, hint.as_ref(), compared), right)
            }
            (false, true) => {
                let left = self.side(left, hint, compared);
                let hint = left.as_ref().map(|l| l.ty.clone()).or(hint.cloned());
                (left, self.side(right, hint.as_ref(), compared))
            }
            _ => (
                self.side(left, hint, compared),
                self.side(right, hint, compared),
            ),
        }
    }
}
