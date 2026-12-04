//! `Number`, `parseInt` and the like.

use crate::ast::{ExprKind, NumberFn};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};

const MEMBERS: &str = "`Number` has `parseInt`, `parseFloat`, `isNaN`, `isFinite`, `isInteger`, \
     `isSafeInteger`, `MAX_SAFE_INTEGER`, `MIN_SAFE_INTEGER`, `MAX_VALUE`, `MIN_VALUE` and `EPSILON` so far";

impl Lowerer {
    /// Is this JavaScript's `Number`, not something of the same name that the file
    /// declares?
    pub(crate) fn is_number_object(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "Number" && self.number_function("Number").is_some())
    }

    /// The global function of this name, unless the file declares its own.
    pub(crate) fn number_function(&self, name: &str) -> Option<NumberFn> {
        let own = self.find(name).is_some() || self.has_value(name) || self.has_type(name);
        if own { None } else { NumberFn::global(name) }
    }

    /// `Number.name(arguments)`
    pub(crate) fn number_call(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let name = callee.property.name.as_str();
        let Some(func) = NumberFn::function(name) else {
            let message = match NumberFn::constant(name) {
                Some(_) => format!("`Number.{name}` is a number, not a function"),
                None => format!("`Number.{name}` is not supported"),
            };
            return Err(self.error(callee.span, message).with_help(MEMBERS));
        };
        Ok(ExprKind::NumberOp {
            func,
            args: self.arguments(arguments)?,
        })
    }

    /// Is this JavaScript's `String`, not something of the same name that the
    /// file declares?
    pub(crate) fn is_string_object(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "String"
                && self.find("String").is_none()
                && !self.has_value("String")
                && !self.has_type("String"))
    }

    /// `String.fromCharCode(codes)`
    pub(crate) fn string_object_call(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let name = callee.property.name.as_str();
        if name != "fromCharCode" {
            let message = format!("`String.{name}` is not supported");
            return Err(self
                .error(callee.span, message)
                .with_help("`String` has `fromCharCode` so far"));
        }
        Ok(ExprKind::NumberOp {
            func: NumberFn::FromCharCode,
            args: self.arguments(arguments)?,
        })
    }

    /// `Number.EPSILON` and the like.
    pub(crate) fn number_constant(
        &mut self,
        node: &js::StaticMemberExpression,
    ) -> Lowered<ExprKind> {
        let name = node.property.name.as_str();
        let Some(func) = NumberFn::constant(name) else {
            // `a.every(Number.isInteger)`: `(value) => Number.isInteger(value)`.
            if let Some(func) = NumberFn::function(name) {
                return self.value_arrow(node.span, |_, value| ExprKind::NumberOp {
                    func,
                    args: vec![value],
                });
            }
            let message = format!("`Number.{name}` is not supported");
            return Err(self.error(node.span, message).with_help(MEMBERS));
        };
        Ok(ExprKind::NumberOp {
            func,
            args: Vec::new(),
        })
    }
}
