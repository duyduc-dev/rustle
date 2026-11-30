//! `if`, and what is known after it.

use crate::narrow;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast;

impl Checker {
    pub(crate) fn if_statement(
        &mut self,
        condition: &ast::Expr,
        then_body: &[ast::Stmt],
        else_body: Option<&[ast::Stmt]>,
    ) -> Option<typed::StmtKind> {
        // Check all three parts before giving up on any of them.
        let facts = self.facts(condition);
        let condition = self.condition(condition);
        let before = self.narrowed.clone();

        self.narrowed = narrow::both(&before, &facts.when_true);
        let checked_then = self.block(then_body);
        let after_then = std::mem::take(&mut self.narrowed);

        self.narrowed = narrow::both(&before, &facts.when_false);
        let checked_else = else_body.map(|body| self.block(body));
        let after_else = std::mem::take(&mut self.narrowed);

        // What follows is reached only from the branches that do not jump away.
        let jumps = |body: &[ast::Stmt]| narrow::jumps_away(&self.exhaustive, body);
        let else_jumps = else_body.is_some_and(jumps);
        self.narrowed = match (jumps(then_body), else_jumps) {
            (true, _) => after_else,
            (false, true) => after_then,
            (false, false) => narrow::either(&after_then, &after_else),
        };
        Some(typed::StmtKind::If {
            condition: condition?,
            then_body: checked_then,
            else_body: checked_else,
        })
    }
}
