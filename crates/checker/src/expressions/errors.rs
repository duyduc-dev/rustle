//! `new Error(message)`, `error.message` and `error instanceof Error`.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    pub(crate) fn new_error(&mut self, class: &str, message: &ast::Expr) -> Option<typed::Expr> {
        Some(typed::Expr {
            ty: Type::Error,
            kind: typed::ExprKind::NewError {
                class: class.to_string(),
                message: Box::new(self.expect(message, &Type::String)?),
            },
        })
    }

    /// Only an `Error` can be asked: JS allows any object, but only errors are
    /// of the three classes.
    pub(crate) fn instance_of(
        &mut self,
        pos: Pos,
        value: &ast::Expr,
        class: &str,
    ) -> Option<typed::Expr> {
        let value = self.value(value, None)?;
        if value.ty != Type::Error {
            let found = type_name(&value.ty);
            let message = format!("`instanceof {class}` needs an `Error`, found `{found}`");
            return self.fail(pos, message);
        }
        Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::InstanceOf {
                value: Box::new(value),
                class: class.to_string(),
            },
        })
    }
}
