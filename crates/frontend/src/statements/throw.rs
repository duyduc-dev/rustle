//! `throw`.

use crate::ast::{Expr, ExprKind, StmtKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};
use oxc_span::GetSpan;

/// The errors JavaScript has built in that can be thrown.
const ERRORS: [&str; 3] = ["Error", "RangeError", "TypeError"];

impl Lowerer {
    /// `throw new Error(message)`. Since nothing can catch it, only the text of
    /// an error is of any use.
    pub(crate) fn throw(&mut self, node: &js::ThrowStatement) -> Lowered<StmtKind> {
        let help = "write `throw new Error(\"what went wrong\")`";
        let unsupported = || {
            self.error(node.span, "only a new `Error` can be thrown")
                .with_help(help)
        };
        let Expression::NewExpression(new) = node.argument.without_parentheses() else {
            return Err(unsupported());
        };
        let Expression::Identifier(class) = &new.callee else {
            return Err(unsupported());
        };
        let name = class.name.as_str();
        // A class or variable of the file may have the same name.
        let own = self.find(name).is_some() || self.types.contains_key(name);
        let Some(error) = ERRORS.into_iter().find(|error| *error == name && !own) else {
            return Err(unsupported());
        };
        if new.type_arguments.is_some() || new.arguments.len() > 1 {
            let message = format!("`new {error}(...)` takes only a message");
            return Err(self.error(new.span, message));
        }
        let message = match self.arguments(&new.arguments)?.pop() {
            Some(message) => message,
            None => Expr {
                pos: self.position(node.argument.span()),
                kind: ExprKind::String(Vec::new()),
            },
        };
        Ok(StmtKind::Throw {
            error,
            message: Box::new(message),
        })
    }
}
