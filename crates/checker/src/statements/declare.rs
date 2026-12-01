//! `let` and `const`.

use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, Annotation, BindingId, Type};

impl Checker {
    pub(crate) fn declaration(
        &mut self,
        id: BindingId,
        name: &str,
        annotation: &Annotation,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let (ty, checked) = match annotation {
            Annotation::Written(ty) => {
                // Recorded first, so later uses are checked even if this fails.
                self.variables.insert(id, ty.clone());
                (ty.clone(), self.expect(value, ty))
            }
            Annotation::FromValue { constant } => self.untyped(id, value, *constant),
        };
        self.note_assigned(id, value, checked.as_ref());
        Some(typed::StmtKind::Let {
            name: name.to_string(),
            ty,
            mutable: self.reassigned.contains(&id) && !self.shared.contains(&id),
            shared: self.shared.contains(&id),
            value: checked?,
        })
    }

    /// A variable that writes no type: its type, and its checked value.
    fn untyped(
        &mut self,
        id: BindingId,
        value: &ast::Expr,
        constant: bool,
    ) -> (Type, Option<typed::Expr>) {
        let literal = constant && self.is_literal_text(value);
        let checked = self.inferred(value, constant);
        let ty = checked
            .as_ref()
            .map_or(Type::Void, |checked| checked.ty.clone());
        self.variables.insert(id, ty.clone());
        if checked.is_none() {
            self.failed.insert(id);
        }
        self.inferred_variables.insert(id);
        if literal {
            self.literal_variables.insert(id);
        }
        (ty, checked)
    }

    /// One name of a destructuring: a variable of the type of its value.
    pub(crate) fn part(
        &mut self,
        id: BindingId,
        name: &str,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let value = self.exact(value, None);
        let ty = value.as_ref().map_or(Type::Void, |value| value.ty.clone());
        self.variables.insert(id, ty.clone());
        if value.is_none() {
            // Later uses of the name then say nothing more.
            self.failed.insert(id);
        }
        let shared = self.shared.contains(&id);
        Some(typed::StmtKind::Let {
            name: name.to_string(),
            ty,
            mutable: self.reassigned.contains(&id) && !shared,
            shared,
            value: value?,
        })
    }
}
