//! Calls.

use crate::ast::DomOp;
use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::ast::TypeKind;
use crate::ast::UnaryOp;
use crate::expressions::query_method;
use crate::lower::DOCUMENT_HELP;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, Expression};
use oxc_span::GetSpan;

impl Lowerer {
    pub(crate) fn call(&mut self, node: &js::CallExpression) -> Lowered<ExprKind> {
        if node.optional {
            // What stands before `?.(` has been found to be there.
            let Some(kind) = self.substitute(node.callee.span()) else {
                return Err(self.error(node.span, "`?.()` cannot be used here"));
            };
            let pos = self.position(node.callee.span());
            return Ok(ExprKind::Apply {
                callee: Box::new(Expr { pos, kind }),
                args: self.arguments(&node.arguments)?,
            });
        }
        let query = match &node.callee {
            Expression::StaticMemberExpression(member) if !member.optional => {
                query_method(member.property.name.as_str()).map(|all| (member, all))
            }
            _ => None,
        };
        if let Some((member, all)) = query {
            if self.is_document(&member.object) {
                return self.query(node, None, all);
            }
            if node.type_arguments.is_some() {
                return self.query(node, Some(&member.object), all);
            }
        }
        if node.type_arguments.is_some() {
            if let Expression::StaticMemberExpression(member) = &node.callee
                && member.property.name.as_str() == "closest"
                && !member.optional
            {
                return self.closest_of(node, &member.object);
            }
            return Err(self.error(node.span, "generic calls are not supported yet"));
        }
        match &node.callee {
            // A variable that holds a function is called like any other value.
            Expression::Identifier(callee)
                if self.find(callee.name.as_str()).is_none()
                    && self.global(callee.name.as_str()).is_none() =>
            {
                self.named_call(node, callee)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_document(&member.object) =>
            {
                let op = match member.property.name.as_str() {
                    "getElementById" => DomOp::GetElementById,
                    "createElement" => DomOp::CreateElement,
                    other => {
                        return Err(self
                            .error(member.span, format!("`document.{other}` is not supported"))
                            .with_help(DOCUMENT_HELP));
                    }
                };
                self.uses_dom.set(true);
                Ok(ExprKind::Document {
                    op,
                    args: self.arguments(&node.arguments)?,
                })
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_array_object(&member.object) =>
            {
                self.array_from(node, member.property.name.as_str())
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_console(&member.object) =>
            {
                self.console_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_number_object(&member.object) =>
            {
                self.number_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_string_object(&member.object) =>
            {
                self.string_object_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_object_global(&member.object) =>
            {
                self.object_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_math(&member.object) =>
            {
                self.math_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional
                    && self
                        .clock(&member.object, member.property.name.as_str())
                        .is_some() =>
            {
                let func = self.clock(&member.object, member.property.name.as_str());
                Ok(ExprKind::Math {
                    func: func.expect("just checked"),
                    args: self.arguments(&node.arguments)?,
                })
            }
            Expression::StaticMemberExpression(member)
                if !member.optional || self.substitute(member.object.span()).is_some() =>
            {
                let method = member.property.name.as_str();
                if let Some(found) = self.static_member(member)? {
                    return self.static_call(&found, node, member);
                }
                self.check_known_object(&member.object, method)?;
                let object = Box::new(self.expression(&member.object)?);
                // A list may be spread into the rest parameter of a method.
                let args = self.spreadable(&node.arguments)?;
                Ok(ExprKind::MethodCall {
                    object,
                    method: method.to_string(),
                    args,
                })
            }
            // Anything else must be a function value, which the checker verifies.
            callee => Ok(ExprKind::Apply {
                callee: Box::new(self.expression(callee)?),
                args: self.arguments(&node.arguments)?,
            }),
        }
    }

    /// A call of a name that no variable has: a built-in or declared function.
    fn named_call(
        &mut self,
        node: &js::CallExpression,
        callee: &js::IdentifierReference,
    ) -> Lowered<ExprKind> {
        let name = callee.name.as_str();
        // `Boolean(x)` is `!!x`.
        let own = self.has_value(name) || self.has_type(name);
        if name == "Boolean" && !own {
            return self.boolean_of(node);
        }
        if name == "String" && !own {
            return self.string_of(node);
        }
        if let Some(func) = self.number_function(name) {
            return Ok(ExprKind::NumberOp {
                func,
                args: self.arguments(&node.arguments)?,
            });
        }
        if let Some(op) = self.timer(name) {
            self.uses_dom.set(true);
            return Ok(ExprKind::Document {
                op,
                args: self.arguments(&node.arguments)?,
            });
        }
        if matches!(self.named_object(name), Some((_, TypeKind::Class))) {
            return Err(self.error(
                callee.span,
                format!("`{name}` is a class: write `new {name}(...)`"),
            ));
        }
        let Some(function) = self.function_named(name) else {
            return Err(self.error(callee.span, format!("cannot find function `{name}`")));
        };
        self.use_function(name, &function, callee.span)?;
        Ok(ExprKind::Call {
            callee: function,
            args: self.spreadable(&node.arguments)?,
        })
    }

    /// `String(x)` is `` `${x}` ``.
    fn string_of(&mut self, node: &js::CallExpression) -> Lowered<ExprKind> {
        let mut args = self.arguments(&node.arguments)?;
        if args.len() > 1 {
            return Err(self.error(node.span, "`String` expects at most 1 argument"));
        }
        Ok(match args.pop() {
            Some(value) => ExprKind::Template {
                texts: vec![Vec::new(), Vec::new()],
                values: vec![value],
            },
            None => ExprKind::String(Vec::new()),
        })
    }

    fn boolean_of(&mut self, node: &js::CallExpression) -> Lowered<ExprKind> {
        let mut args = self.arguments(&node.arguments)?;
        let (Some(value), true) = (args.pop(), args.is_empty()) else {
            return Err(self.error(node.span, "`Boolean` expects 1 argument"));
        };
        let pos = value.pos;
        let not = |operand| ExprKind::Unary {
            op: UnaryOp::Not,
            operand: Box::new(operand),
        };
        let once = Expr {
            pos,
            kind: not(value),
        };
        Ok(not(once))
    }
}
