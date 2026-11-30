//! `for ... of`.

use crate::narrow;
use crate::state::Checker;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, BindingId};

impl Checker {
    pub(crate) fn for_of(
        &mut self,
        id: BindingId,
        name: &str,
        second: Option<&(BindingId, String)>,
        iterable: &ast::Expr,
        body: &[ast::Stmt],
    ) -> Option<typed::StmtKind> {
        let (iterable, item, second) = match second {
            None => {
                let (iterable, item) = self.walked(iterable)?;
                (iterable, item, None)
            }
            Some((value_id, value_name)) => {
                let (map, key, value) = self.pairs(iterable)?;
                self.variables.insert(*value_id, value);
                let variable = self.loop_variable(*value_id, value_name);
                (map, key, Some(variable))
            }
        };
        self.variables.insert(id, item);
        let mut in_loop = HashSet::new();
        narrow::assigned(body, &mut in_loop);
        let entry = narrow::without(&self.narrowed, &in_loop);
        self.narrowed = entry.clone();
        let checked_body = self.block(body);
        self.narrowed = entry;
        let first = self.loop_variable(id, name);
        Some(typed::StmtKind::ForOf {
            name: first.name,
            mutable: first.mutable,
            shared: first.shared,
            second,
            iterable,
            body: checked_body,
        })
    }

    fn loop_variable(&self, id: BindingId, name: &str) -> typed::LoopVariable {
        let shared = self.shared.contains(&id);
        typed::LoopVariable {
            name: name.to_string(),
            mutable: self.reassigned.contains(&id) && !shared,
            shared,
        }
    }
}
