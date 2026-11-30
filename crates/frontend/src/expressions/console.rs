//! The `console`.

use crate::ast::{ConsoleMethod, ExprKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};

const HELP: &str = "`console` offers `log`, `error`, `warn`, `info`, `debug`, `trace`, \
     `dir`, `dirxml`, `table`, `group`, `groupCollapsed`, `groupEnd`, `time`, `timeLog`, \
     `timeEnd`, `count`, `countReset`, `assert` and `clear`";

impl Lowerer {
    /// Is this the `console`, not something of the same name that the file
    /// declares?
    pub(crate) fn is_console(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "console"
                && self.find("console").is_none()
                && !self.globals.contains_key("console")
                && !self.function_names.contains("console"))
    }

    /// `console.name(arguments)`
    pub(crate) fn console_call(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let name = callee.property.name.as_str();
        let Some(method) = ConsoleMethod::from_name(name) else {
            let message = format!("`console.{name}` is not supported");
            return Err(self.error(callee.span, message).with_help(HELP));
        };
        Ok(ExprKind::Console {
            method,
            args: self.arguments(arguments)?,
        })
    }

    /// `console` or `console.something` where a value is wanted.
    pub(crate) fn console_value(&self, span: oxc_span::Span) -> crate::diagnostic::Diagnostic {
        self.error(span, "`console` can only be used to call its methods")
    }
}
