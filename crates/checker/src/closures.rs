//! Arrow functions, function values and the array methods that take callbacks.
//!
//! A closure sees variables, not copies of their values, as in JS. A variable that
//! a closure captures and that is also assigned lives in a shared cell.

use tsrs_frontend::ast::{self, BindingId, ExprKind, Pos, Type};

use crate::typed::ArrayMethod as Method;
use crate::{Checker, always_returns_in, narrow, type_name, typed};

impl Checker {
    /// How to read or write this variable.
    pub(crate) fn variable_kind(&self, id: BindingId, name: &str) -> typed::ExprKind {
        if self.shared.contains(&id) {
            typed::ExprKind::SharedVariable(name.to_string())
        } else {
            typed::ExprKind::Variable(name.to_string())
        }
    }

    pub(crate) fn arrow(&mut self, arrow: &ast::Arrow) -> Option<typed::Expr> {
        if self.building() && arrow.uses_this {
            return self.fail(
                arrow.pos,
                "`this` cannot be used until every field has a value",
            );
        }
        // The arrow function has its own return type, and `return` inside one is
        // fine even in a constructor.
        let outer_return = std::mem::replace(&mut self.return_type, arrow.return_type.clone());
        let outer_name =
            std::mem::replace(&mut self.function_name, "this arrow function".to_string());
        let outer_constructor = self.constructor.take();
        let outer_narrowed = self.narrowed.clone();
        // It may run later. Only variables that are never reassigned are still
        // what a check outside found them to be.
        self.narrowed = narrow::without(&outer_narrowed, &self.reassigned);

        for param in &arrow.params {
            self.variables.insert(param.id, param.ty.clone());
        }
        let body = self.block(&arrow.body);
        let complete =
            arrow.return_type == Type::Void || always_returns_in(&self.exhaustive, &arrow.body);
        let help = self.missing_return_help(&arrow.body);

        self.return_type = outer_return;
        self.function_name = outer_name;
        self.constructor = outer_constructor;
        self.narrowed = outer_narrowed;

        if !complete {
            return self.fail_with_help(
                arrow.pos,
                "this arrow function does not return a value on every path",
                help,
            );
        }
        let captures = arrow
            .captures
            .iter()
            .map(|(id, name)| typed::Capture {
                name: name.clone(),
                ty: self.variables[id].clone(),
                shared: self.shared.contains(id),
            })
            .collect();
        let ty = Type::Function {
            params: arrow.params.iter().map(|param| param.ty.clone()).collect(),
            returns: Box::new(arrow.return_type.clone()),
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Arrow(Box::new(typed::Arrow {
                id: arrow.id,
                line: arrow.pos.line,
                params: self.params(&arrow.params),
                return_type: arrow.return_type.clone(),
                body,
                captures,
                uses_this: arrow.uses_this,
            })),
        })
    }

    /// A top-level function used as a value.
    pub(crate) fn function_value(&mut self, name: &str) -> Option<typed::Expr> {
        let signature = &self.signatures[name];
        Some(typed::Expr {
            ty: Type::Function {
                params: signature.params.clone(),
                returns: Box::new(signature.return_type.clone()),
            },
            kind: typed::ExprKind::FunctionRef(name.to_string()),
        })
    }

    /// `callee(args)` where `callee` is a value.
    pub(crate) fn apply(
        &mut self,
        pos: Pos,
        callee: &ast::Expr,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let name = match &callee.kind {
            ExprKind::Variable { name, .. } => name.clone(),
            _ => "function".to_string(),
        };
        let checked = self.value(callee, None)?;
        if matches!(checked.ty, Type::Nullable(_)) {
            return self.may_be_null(callee, &checked.ty);
        }
        if !matches!(checked.ty, Type::Function { .. }) {
            let message = match &callee.kind {
                ExprKind::Variable { name, .. } => format!("`{name}` is not a function"),
                _ => format!("a `{}` is not a function", type_name(&checked.ty)),
            };
            return self.fail(pos, message);
        }
        self.apply_value(pos, &name, checked, args)
    }

    /// Calls an already checked function value. `name` is for error messages.
    pub(crate) fn apply_value(
        &mut self,
        pos: Pos,
        name: &str,
        callee: typed::Expr,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let (params, returns) = match &callee.ty {
            Type::Function { params, returns } => (params.clone(), (**returns).clone()),
            Type::Nullable(_) => {
                let message = format!("`{name}` may be `null`");
                let help = "copy it into a variable and check that first";
                return self.fail_with_help(pos, message, help);
            }
            _ => return self.fail(pos, format!("`{name}` is not a method")),
        };
        let args = self.arguments(pos, name, &params, args)?;
        Some(typed::Expr {
            ty: returns,
            kind: typed::ExprKind::Apply {
                callee: Box::new(callee),
                args,
            },
        })
    }

    /// `map`, `filter` and the other methods that take a callback.
    pub(crate) fn array_call(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        name: &str,
        method: typed::ArrayMethod,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let reduce = method == Method::Reduce;
        let expected_args = if reduce { 2 } else { 1 };
        if args.len() != expected_args {
            self.wrong_argument_count(pos, name, expected_args, args.len());
            for arg in args {
                self.value(arg, None);
            }
            return None;
        }
        let callback_ast = &args[0];
        let callback = self.value(callback_ast, None)?;
        let Type::Function { params, returns } = callback.ty.clone() else {
            let found = type_name(&callback.ty);
            return self.fail(
                callback_ast.pos,
                format!("`{name}` needs a function, found `{found}`"),
            );
        };
        // `reduce` passes the running total before the item.
        let fixed = if reduce { 2 } else { 1 };
        if params.len() != fixed && params.len() != fixed + 1 {
            let shape = if reduce {
                "(total, item) or (total, item, index)"
            } else {
                "(item) or (item, index)"
            };
            return self.fail(
                callback_ast.pos,
                format!("the callback of `{name}` should take {shape}"),
            );
        }
        let item = &params[fixed - 1];
        if *item != element {
            return self.fail(
                callback_ast.pos,
                format!(
                    "the callback of `{name}` takes `{}`, but the items are `{}`",
                    type_name(item),
                    type_name(&element)
                ),
            );
        }
        let index = params.get(fixed).cloned();
        if let Some(index) = &index
            && !matches!(index, Type::I32 | Type::Number)
        {
            return self.fail(
                callback_ast.pos,
                format!(
                    "the index of a callback is a number, not `{}`",
                    type_name(index)
                ),
            );
        }
        let returns = *returns;
        // What the callback must return, if it may not return anything, and what
        // the whole call gives.
        let (needs, ty) = match method {
            Method::Map if returns == Type::Void => (Some("a value".to_string()), Type::Void),
            Method::Map => (None, Type::Array(Box::new(returns.clone()))),
            Method::ForEach => (None, Type::Void),
            Method::Filter | Method::Some | Method::Every | Method::FindIndex => {
                let needs = (returns != Type::Boolean).then(|| "a `boolean`".to_string());
                let ty = match method {
                    Method::Filter => Type::Array(Box::new(element.clone())),
                    Method::FindIndex => Type::I32,
                    _ => Type::Boolean,
                };
                (needs, ty)
            }
            Method::Reduce => {
                let total = &params[0];
                let needs = (returns != *total)
                    .then(|| format!("`{}`, like its first parameter", type_name(total)));
                (needs, returns.clone())
            }
        };
        if let Some(needs) = needs {
            return self.fail(
                callback_ast.pos,
                format!("the callback of `{name}` must return {needs}"),
            );
        }
        let initial = match args.get(1) {
            Some(initial) => Some(Box::new(self.expect(initial, &returns)?)),
            None => None,
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::ArrayCall {
                object: Box::new(object),
                method,
                callback: Box::new(callback),
                index,
                initial,
            },
        })
    }
}
