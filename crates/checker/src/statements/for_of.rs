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
        iterable: &ast::Expr,
        body: &[ast::Stmt],
    ) -> Option<typed::StmtKind> {
        let (iterable, item) = self.walked(iterable)?;
        self.variables.insert(id, item);
        let mut in_loop = HashSet::new();
        narrow::assigned(body, &mut in_loop);
        let entry = narrow::without(&self.narrowed, &in_loop);
        self.narrowed = entry.clone();
        let checked_body = self.block(body);
        self.narrowed = entry;
        Some(typed::StmtKind::ForOf {
            name: name.to_string(),
            mutable: self.reassigned.contains(&id) && !self.shared.contains(&id),
            shared: self.shared.contains(&id),
            iterable,
            body: checked_body,
        })
    }
}
