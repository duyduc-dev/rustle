//! Calls of a name: a declared function or a built-in, `String(x)` and `Boolean(x)`.

use crate::ast::Arrow;
use crate::ast::ConsoleMethod;
use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::ast::NumberFn;
use crate::ast::Param;
use crate::ast::Stmt;
use crate::ast::StmtKind;
use crate::ast::Type;
use crate::ast::TypeKind;
use crate::ast::UnaryOp;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js};
use std::collections::{HashMap, HashSet};

impl Lowerer {
    /// A call of a name that no variable has: a built-in or declared function.
    pub(super) fn named_call(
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
        if name == "structuredClone" && !own && self.function_named(name).is_none() {
            let args = self.arguments(&node.arguments)?;
            if args.len() != 1 {
                let message = "`structuredClone` takes the value to copy: `structuredClone(value)`";
                return Err(self.error(callee.span, message));
            }
            return Ok(ExprKind::Console {
                method: ConsoleMethod::Clone,
                args,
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
        if self.generic_functions.contains(&function) {
            let mut type_args = Vec::new();
            if let Some(written) = &node.type_arguments {
                for ty in &written.params {
                    type_args.push(self.held_type(ty)?);
                }
            }
            return Ok(ExprKind::GenericCall {
                callee: function,
                type_args,
                args: self.spreadable(&node.arguments)?,
            });
        }
        if let Some(written) = &node.type_arguments {
            let message = format!("`{name}` has no type parameters");
            return Err(self.error(written.span, message));
        }
        Ok(ExprKind::Call {
            callee: function,
            args: self.spreadable(&node.arguments)?,
        })
    }

    /// `Number`, `String` or `Boolean` used as a function value, as in
    /// `.map(Number)`: the arrow function `(x) => Number(x)`, which takes its type
    /// from where it is used. `None` for any other name.
    pub(crate) fn callable_value(
        &mut self,
        name: &str,
        span: oxc_span::Span,
    ) -> Lowered<Option<ExprKind>> {
        let own = self.find(name).is_some() || self.has_value(name) || self.has_type(name);
        if own || !matches!(name, "Number" | "String" | "Boolean") {
            return Ok(None);
        }
        let name = name.to_string();
        let arrow = self.value_arrow(span, move |pos, value| match name.as_str() {
            "Number" => ExprKind::NumberOp {
                func: NumberFn::Convert,
                args: vec![value],
            },
            "String" => ExprKind::Template {
                texts: vec![Vec::new(), Vec::new()],
                values: vec![value],
            },
            _ => {
                let not = |operand| Expr {
                    pos,
                    kind: ExprKind::Unary {
                        op: UnaryOp::Not,
                        operand: Box::new(operand),
                    },
                };
                not(not(value)).kind
            }
        })?;
        Ok(Some(arrow))
    }

    /// The arrow function `(value) => body`, which takes its type from where it is
    /// used. `body` is made from the parameter.
    pub(crate) fn value_arrow(
        &mut self,
        span: oxc_span::Span,
        body: impl FnOnce(crate::ast::Pos, Expr) -> ExprKind,
    ) -> Lowered<ExprKind> {
        let pos = self.position(span);
        let id = self.arrow_count;
        self.arrow_count += 1;
        self.scopes.push(HashMap::new());
        let param = self.declare("value", false, span);
        self.scopes.pop();
        let param = param?;
        let value = Expr {
            pos,
            kind: ExprKind::Variable {
                id: param,
                name: "value".to_string(),
            },
        };
        let body = body(pos, value);
        Ok(ExprKind::Arrow(Box::new(Arrow {
            id,
            params: vec![Param {
                id: param,
                name: "value".to_string(),
                ty: Type::Void,
                default: None,
                rest: false,
            }],
            untyped: HashSet::from([param]),
            return_type: None,
            concise: true,
            body: vec![Stmt {
                pos,
                kind: StmtKind::Return(Some(Expr { pos, kind: body })),
            }],
            captures: Vec::new(),
            uses_this: false,
            weak_self: None,
            pos,
        })))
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
