//! `/a/g` and `new RegExp("a", "g")`.

use crate::ast::{Expr, ExprKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast as js;

impl Lowerer {
    /// A literal makes a new object each time it is evaluated, as `new RegExp` does.
    pub(crate) fn regexp_literal(&self, node: &js::RegExpLiteral) -> ExprKind {
        let text = |text: &str| Expr {
            pos: self.position(node.span),
            kind: ExprKind::String(text.encode_utf16().collect()),
        };
        let pattern = text(node.regex.pattern.text.as_str());
        let flags = node.regex.flags.to_string();
        ExprKind::NewRegExp {
            pattern: Box::new(pattern),
            flags: (!flags.is_empty()).then(|| Box::new(text(&flags))),
        }
    }

    /// `new RegExp(pattern)` or `new RegExp(pattern, flags)`.
    pub(crate) fn new_regexp(&mut self, node: &js::NewExpression) -> Lowered<ExprKind> {
        let mut arguments = self.arguments(&node.arguments)?;
        if node.type_arguments.is_some() || arguments.is_empty() || arguments.len() > 2 {
            return Err(self.error(
                node.span,
                "`new RegExp` takes a pattern and, optionally, flags: `new RegExp(\"a\", \"g\")`",
            ));
        }
        let flags = (arguments.len() == 2).then(|| Box::new(arguments.remove(1)));
        Ok(ExprKind::NewRegExp {
            pattern: Box::new(arguments.remove(0)),
            flags,
        })
    }
}

impl Lowerer {
    /// `new Date()`, `new Date(milliseconds)`, `new Date(text)` or `new Date(year, month, ...)`.
    pub(crate) fn new_date(&mut self, node: &js::NewExpression) -> Lowered<ExprKind> {
        let mut arguments = self.arguments(&node.arguments)?;
        if node.type_arguments.is_some() || arguments.len() > 7 {
            return Err(self.error(
                node.span,
                "`new Date` takes nothing, milliseconds, a text, or a year and month with up to five more numbers: `new Date(0)`, `new Date(\"2020-01-31\")`, `new Date(2020, 0, 31)`",
            ));
        }
        if arguments.len() >= 2 {
            return Ok(ExprKind::NewDateParts(arguments));
        }
        Ok(ExprKind::NewDate(arguments.pop().map(Box::new)))
    }
}
