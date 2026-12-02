//! JavaScript's `Object.keys` and `Object.values`, for a `Record`.

use crate::ast::{ExprKind, ObjectViewKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};

impl Lowerer {
    /// Is this JavaScript's `Object`, not something of the same name that the
    /// file declares?
    pub(crate) fn is_object_global(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "Object"
                && self.find("Object").is_none()
                && !self.has_value("Object")
                && !self.has_type("Object"))
    }

    /// `Object.name(arguments)`
    pub(crate) fn object_call(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let name = callee.property.name.as_str();
        let view = match name {
            "keys" => ObjectViewKind::Keys,
            "values" => ObjectViewKind::Values,
            "entries" => ObjectViewKind::Entries,
            _ => {
                let message = format!("`Object.{name}` is not supported");
                return Err(self.error(callee.span, message).with_help(
                    "`Object` has `keys`, `values` and `entries`, for a `Record`, so far",
                ));
            }
        };
        let [argument] = arguments else {
            let message = format!("`Object.{name}` takes one argument");
            return Err(self.error(callee.span, message));
        };
        let Some(object) = argument.as_expression() else {
            return Err(self.error(callee.span, "`...` is not supported here"));
        };
        Ok(ExprKind::ObjectView {
            object: Box::new(self.expression(object)?),
            view,
        })
    }
}
