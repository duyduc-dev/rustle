//! `for ... of`.

use crate::narrow;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, BindingId, Type};

impl Checker {
    pub(crate) fn for_of(
        &mut self,
        id: BindingId,
        name: &str,
        iterable: &ast::Expr,
        body: &[ast::Stmt],
    ) -> Option<typed::StmtKind> {
        let iterable_pos = iterable.pos;
        let iterable_ast = iterable;
        let iterable = self.iterable(iterable)?;
        if matches!(iterable.ty, Type::Nullable(_)) {
            return self.may_be_null(iterable_ast, &iterable.ty);
        }
        let Type::Array(element) = &iterable.ty else {
            let found = type_name(&iterable.ty);
            return self.fail(
                iterable_pos,
                format!("`for ... of` works on arrays, found `{found}`"),
            );
        };
        self.variables.insert(id, (**element).clone());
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
