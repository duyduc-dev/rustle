//! `i++`, `a = b` and the like used as a value.

use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast;

impl Checker {
    /// The assignment is checked as the statement it is, and the value is read
    /// from its place: first for `x++`, and afterwards for the rest.
    pub(crate) fn effect_value(
        &mut self,
        effect: &ast::Stmt,
        read: &ast::Expr,
        before: bool,
    ) -> Option<typed::Expr> {
        let earlier = if before {
            Some(self.value(read, None)?)
        } else {
            None
        };
        let effect = self.statement(effect)?;
        let read = match earlier {
            Some(read) => read,
            None => self.value(read, None)?,
        };
        Some(typed::Expr {
            ty: read.ty.clone(),
            kind: typed::ExprKind::Effect {
                effect: Box::new(effect),
                read: Box::new(read),
                before,
            },
        })
    }
}
