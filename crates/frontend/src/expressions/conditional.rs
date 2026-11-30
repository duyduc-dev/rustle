//! `condition ? a : b`.

use crate::ast::ExprKind;
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast as js;

impl Lowerer {
    pub(crate) fn conditional(&mut self, node: &js::ConditionalExpression) -> Lowered<ExprKind> {
        Ok(ExprKind::Conditional {
            condition: Box::new(self.expression(&node.test)?),
            then_value: Box::new(self.expression(&node.consequent)?),
            else_value: Box::new(self.expression(&node.alternate)?),
        })
    }
}
