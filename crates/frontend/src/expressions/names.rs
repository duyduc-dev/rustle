//! A name used as a value, and `this`.

use crate::ast::{Expr, ExprKind, NumberFn};
use crate::lower::{BUILTINS, DOCUMENT_HELP, Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};
use oxc_span::Span;

impl Lowerer {
    /// A variable, or a function used as a value.
    pub(crate) fn identifier(
        &mut self,
        expression: &Expression,
        node: &js::IdentifierReference,
    ) -> Lowered<ExprKind> {
        let span = node.span;
        if node.name == "undefined" && self.find("undefined").is_none() {
            return Ok(ExprKind::Undefined);
        }
        let name = node.name.as_str();
        // `NaN` and `Infinity` are names of the language, unless the program
        // declares its own.
        if matches!(name, "NaN" | "Infinity") && self.find(name).is_none() {
            let func = match name {
                "NaN" => NumberFn::NotANumber,
                _ => NumberFn::PositiveInfinity,
            };
            return Ok(ExprKind::NumberOp {
                func,
                args: Vec::new(),
            });
        }
        if self.is_document(expression) {
            return Err(self
                .error(span, "`document` cannot be used as a value")
                .with_help(DOCUMENT_HELP));
        }
        if self.is_console(expression) {
            return Err(self.console_value(span));
        }
        if let Some(enum_name) = self.enum_object(expression) {
            let first = self
                .enum_declared(&enum_name)
                .and_then(|declared| declared.members.first())
                .map_or("Member", |member| member.name.as_str())
                .to_string();
            let message =
                format!("an enum can only be used through its members, as in `{name}.{first}`");
            return Err(self.error(span, message));
        }
        if self.is_math(expression) {
            return Err(self
                .error(span, "`Math` cannot be used as a value")
                .with_help("use one of its functions, such as `Math.floor(x)`"));
        }
        if let Some(arrow) = self.callable_value(name, span)? {
            return Ok(arrow);
        }
        if self.find(name).is_none()
            && let Some(function) = self.function_named(name)
        {
            if BUILTINS.contains(&name) {
                return Err(self.error(span, format!("`{name}` can only be called")));
            }
            if self.generic_functions.contains(&function) {
                let message =
                    format!("a generic function must be called: `{name}` has type parameters");
                return Err(self.error(span, message));
            }
            self.use_function(name, &function, span)?;
            return Ok(ExprKind::FunctionValue(function));
        }
        if let Some(global) = self.global(name) {
            return self.global_read(name, global, span);
        }
        let binding = self.variable(name, node.span)?;
        Ok(ExprKind::Variable {
            id: binding.id,
            name: node.name.to_string(),
        })
    }

    /// A read of the variable called `name`.
    pub(crate) fn name_read(&mut self, name: &str, span: Span) -> Lowered<Expr> {
        let pos = self.position(span);
        let kind = match self.global(name) {
            Some(global) => self.global_read(name, global, span)?,
            None => {
                let binding = self.variable(name, span)?;
                ExprKind::Variable {
                    id: binding.id,
                    name: name.to_string(),
                }
            }
        };
        Ok(Expr { pos, kind })
    }

    pub(crate) fn this(&mut self, span: Span) -> Lowered<ExprKind> {
        if self.in_literal_method {
            return Err(self
                .error(
                    span,
                    "`this` cannot be used in a method of an object literal",
                )
                .with_help("use a class, or name the object"));
        }
        if !self.in_class {
            if let Some(class) = self.current_class.as_ref().filter(|_| self.in_static) {
                let message = "`this` cannot be used in a `static` member";
                return Err(self
                    .error(span, message)
                    .with_help(format!("write the name of the class: `{class}`")));
            }
            return Err(self.error(span, "`this` can only be used in a method or constructor"));
        }
        for closure in &mut self.closures {
            closure.uses_this = true;
        }
        Ok(ExprKind::This)
    }
}
