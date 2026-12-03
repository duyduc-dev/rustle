//! JavaScript's `JSON`.

use crate::ast::{ConsoleMethod, ExprKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};

const STRINGIFY_HELP: &str = "`JSON.stringify` takes a value, or a value, `null` and an indent: \
     `JSON.stringify(value, null, 2)`";

impl Lowerer {
    /// Is this JavaScript's `JSON`, not something of the same name that the file
    /// declares?
    pub(crate) fn is_json(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "JSON"
                && self.find("JSON").is_none()
                && !self.has_value("JSON")
                && !self.has_type("JSON"))
    }

    /// `JSON.name(arguments)`
    pub(crate) fn json_call(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let name = callee.property.name.as_str();
        match name {
            "stringify" => {}
            "parse" => return self.json_parse_call(callee, arguments),
            _ => {
                let message = format!("`JSON.{name}` is not supported");
                return Err(self.error(callee.span, message));
            }
        }
        let mut args = self.arguments(arguments)?;
        match args.len() {
            1 => {}
            3 => {
                if !matches!(args[1].kind, ExprKind::Null) {
                    let message = "a replacer is not supported: write `null`";
                    return Err(self.error(callee.span, message));
                }
                args.remove(1);
            }
            _ => return Err(self.error(callee.span, STRINGIFY_HELP)),
        }
        Ok(ExprKind::Console {
            method: ConsoleMethod::Stringify,
            args,
        })
    }

    /// `JSON.parse(text)`
    fn json_parse_call(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let args = self.arguments(arguments)?;
        match args.len() {
            1 => Ok(ExprKind::Console {
                method: ConsoleMethod::Parse,
                args,
            }),
            2 => Err(self.error(callee.span, "a reviver is not supported")),
            _ => Err(self.error(
                callee.span,
                "`JSON.parse` takes the text: `JSON.parse(text)`",
            )),
        }
    }
}
