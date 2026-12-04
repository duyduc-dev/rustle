//! `while` and `for`, and what is known inside and after them.

use crate::narrow;
use crate::state::Checker;
use crate::statements::has_break;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, BindingId};

impl Checker {
    pub(crate) fn loop_statement(
        &mut self,
        init: &[ast::Stmt],
        condition: Option<&ast::Expr>,
        update: Option<&ast::Stmt>,
        body: &[ast::Stmt],
    ) -> Option<typed::StmtKind> {
        // The loop body may run again after any of its assignments.
        let mut in_body = HashSet::new();
        narrow::assigned(body, &mut in_body);
        // Any of its calls may change a top-level variable, in an earlier turn.
        in_body.extend(self.global_ids.values().copied());
        let step = self.counter_step(init, update, &in_body);
        let (mut init, rebind) = self.loop_init(init, &in_body);
        let counter =
            step.and_then(|(id, step)| Some((self.declare_counter(id, &mut init)?, step)));

        let mut in_loop = in_body.clone();
        if let Some(update) = update {
            narrow::assigned(std::slice::from_ref(update), &mut in_loop);
        }
        let entry = narrow::without(&self.narrowed, &in_loop);

        self.narrowed = entry.clone();
        let facts = condition.map(|c| self.facts(c));
        let checked_condition = condition.map(|c| self.condition(c));
        let (holds, fails) = match facts {
            Some(facts) => (facts.when_true, facts.when_false),
            None => Default::default(),
        };

        self.narrowed = narrow::both(&entry, &holds);
        let checked_body = self.block(body);

        // The update follows the body, which may have undone the facts.
        let still_holds = narrow::without(&holds, &in_body);
        self.narrowed = narrow::both(&entry, &still_holds);
        let mut checked_update = update.map(|u| self.statement(u));
        if let (Some((name, step)), Some(Some(update))) = (counter, &mut checked_update) {
            update.kind = typed::StmtKind::StepCounter { name, step };
        }

        // Without a `break`, the loop ends only when the condition fails.
        self.narrowed = if has_break(body) {
            entry
        } else {
            narrow::both(&entry, &fails)
        };
        Some(typed::StmtKind::Loop {
            label: None,
            rebind,
            init,
            condition: match checked_condition {
                Some(checked) => Some(checked?),
                None => None,
            },
            update: match checked_update {
                Some(checked) => Some(Box::new(checked?)),
                None => None,
            },
            body: checked_body,
        })
    }

    /// The statements before a `for` loop, with the names of the shared loop
    /// variables, which get a new cell each time around.
    fn loop_init(
        &mut self,
        init: &[ast::Stmt],
        in_body: &HashSet<BindingId>,
    ) -> (Vec<typed::Stmt>, Vec<String>) {
        // A loop variable that only the update changes stays the same for as
        // long as the closures of one round can see it, so they can simply copy
        // it.
        for statement in init {
            if let ast::StmtKind::Let { id, .. } = &statement.kind
                && !in_body.contains(id)
                && !self.assigned_by_closures.contains(id)
            {
                self.shared.remove(id);
            }
        }

        let mut init = self.block(init);
        // A shared loop variable is replaced by a new cell each time around, so
        // it must be `mut`.
        let mut rebind = Vec::new();
        for statement in &mut init {
            if let typed::StmtKind::Let {
                name,
                shared: true,
                mutable,
                ..
            } = &mut statement.kind
            {
                *mutable = true;
                rebind.push(name.clone());
            }
        }
        (init, rebind)
    }
}
