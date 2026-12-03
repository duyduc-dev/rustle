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
        if !matches!(class, "Error" | "RangeError" | "TypeError") {
            return self.instance_of_class(pos, value, class);
        }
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

impl Checker {
    /// `value instanceof Class` for a class of the program: `value` is an
    /// interface or a base class, which `Class` is.
    fn instance_of_class(
        &mut self,
        pos: Pos,
        value: &ast::Expr,
        class: &str,
    ) -> Option<typed::Expr> {
        let value = self.value(value, None)?;
        let subject = match &value.ty {
            Type::Nullable(inner, _) => &**inner,
            other => other,
        };
        let interface = match subject {
            Type::Object(name) if self.types.get(name).is_some_and(|info| info.is_trait) => {
                name.clone()
            }
            _ => {
                let found = type_name(&value.ty);
                let message = format!(
                    "`instanceof` needs a value of an interface or a base class, found `{found}`"
                );
                return self.fail(pos, message);
            }
        };
        let is_it = interface == class
            || self
                .types
                .get(class)
                .is_some_and(|info| info.implements.contains(&interface));
        if !is_it {
            let written = type_name(&Type::Object(class.to_string()));
            let message = format!(
                "a value of `{interface}` can never be a `{written}`: `{written}` does not implement `{interface}`"
            );
            return self.fail(pos, message);
        }
        self.casts.insert((interface, class.to_string()));
        Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::IsInstance {
                value: Box::new(value),
                class: class.to_string(),
            },
        })
    }
}
