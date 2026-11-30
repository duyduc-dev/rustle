//! `let` and `const`.

use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BindingId, Type};

impl Checker {
    pub(crate) fn declaration(
        &mut self,
        id: BindingId,
        name: &str,
        ty: &Type,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        // Recorded first, so later uses are checked even if this fails.
        self.variables.insert(id, ty.clone());
        let checked = self.expect(value, ty);
        self.note_assigned(id, value, checked.as_ref());
        Some(typed::StmtKind::Let {
            name: name.to_string(),
            ty: ty.clone(),
            mutable: self.reassigned.contains(&id) && !self.shared.contains(&id),
            shared: self.shared.contains(&id),
            value: checked?,
        })
    }
}
