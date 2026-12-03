//! `object.method<number>(args)`: a method called with its types written.

use crate::ast::ExprKind;
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};

impl Lowerer {
    /// Is the receiver one of the built-in objects, whose calls never have types?
    pub(crate) fn is_special_object(&self, object: &Expression, method: &str) -> bool {
        self.is_document(object)
            || self.is_array_object(object)
            || self.is_console(object)
            || self.is_number_object(object)
            || self.is_string_object(object)
            || self.is_json(object)
            || self.is_object_global(object)
            || self.is_math(object)
            || self.clock(object, method).is_some()
    }

    pub(crate) fn generic_method_call(
        &mut self,
        node: &js::CallExpression,
        member: &js::StaticMemberExpression,
    ) -> Lowered<ExprKind> {
        let method = member.property.name.as_str();
        if self.static_member(member)?.is_some() {
            let message = format!("`{method}` is a `static` member: it has no type parameters yet");
            return Err(self.error(member.span, message));
        }
        self.check_known_object(&member.object, method)?;
        let object = Box::new(self.expression(&member.object)?);
        let mut type_args = Vec::new();
        if let Some(written) = &node.type_arguments {
            for ty in &written.params {
                type_args.push(self.held_type(ty)?);
            }
        }
        let args = self.spreadable(&node.arguments)?;
        Ok(ExprKind::GenericMethodCall {
            object,
            method: method.to_string(),
            type_args,
            args,
        })
    }
}
