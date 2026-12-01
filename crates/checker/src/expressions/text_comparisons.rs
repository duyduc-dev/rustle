//! `===` and `!==` with a literal text.

use crate::conversions::widen_text;
use crate::conversions::without_null;
use crate::diagnostics::describe;
use crate::expressions::Sides;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Type};

impl Checker {
    /// The two sides of a comparison where one is written as a string. As in TS,
    /// a value of a few texts cannot be compared with any other.
    pub(crate) fn text_operands(&mut self, left: &ast::Expr, right: &ast::Expr) -> Sides {
        if let ExprKind::String(units) = &right.kind {
            let left = self.compared_with(left, right, units);
            (left, self.value(right, None))
        } else if let ExprKind::String(units) = &left.kind {
            let right = self.compared_with(right, left, units);
            (self.value(left, None), right)
        } else {
            unreachable!("one side is a string");
        }
    }

    fn compared_with(
        &mut self,
        value: &ast::Expr,
        literal: &ast::Expr,
        units: &[u16],
    ) -> Option<typed::Expr> {
        let checked = self.either(value, None)?;
        if let Type::Text(texts) = without_null(&checked.ty) {
            let text = String::from_utf16_lossy(units);
            if !texts.contains(&text) {
                let subject = describe(value);
                return self.fail(literal.pos, format!("{subject} is never \"{text}\""));
            }
        }
        Some(widen_text(checked))
    }
}
