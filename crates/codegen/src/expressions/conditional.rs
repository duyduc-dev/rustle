//! `condition ? a : b`, written as Rust's `if` expression.

use crate::generator::Generator;
use crate::needs::Need;
use tsrs_checker::typed::{Expr, ExprKind};

impl Generator {
    /// A value that stands alone, such as the value of a `let`: a conditional
    /// needs no parentheses there.
    pub(crate) fn whole(&mut self, value: &Expr) -> String {
        match &value.kind {
            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            } => self.if_expression(condition, then_value, else_value),
            _ => self.expression(value),
        }
    }

    /// `if condition { a } else { b }`, which in Rust gives a value.
    pub(crate) fn if_expression(
        &mut self,
        condition: &Expr,
        then_value: &Expr,
        else_value: &Expr,
    ) -> String {
        self.need(Need::Conditional);
        let condition = self.expression(condition);
        let then_value = self.branch(then_value);
        let else_value = self.branch(else_value);
        format!("if {condition} {{ {then_value} }} else {{ {else_value} }}")
    }

    /// One side. A new closure must say which function type it is meant as.
    fn branch(&mut self, value: &Expr) -> String {
        match value.kind {
            ExprKind::Conditional { .. } => self.whole(value),
            _ => self.array_item(value),
        }
    }
}
