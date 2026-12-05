//! Calls to functions.

use crate::expressions::Chain;
use crate::state::Checker;
use crate::state::Signature;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

impl Checker {
    /// A call whose result is ignored.
    pub(crate) fn call_statement(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.call_statement_kind(expr)?;
        // What ran just now may have changed a top-level variable.
        self.note_code_ran(&checked);
        Some(checked)
    }

    fn call_statement_kind(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        match &expr.kind {
            // A method may return nothing, which only a statement allows.
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => self.method_call(expr.pos, object, method, args, None),
            ExprKind::GenericMethodCall {
                object,
                method,
                type_args,
                args,
            } => self.written_method_call(expr.pos, object, method, type_args, args, None),
            ExprKind::Console { method, args } => self.console(expr.pos, *method, args),
            ExprKind::Optional {
                object,
                id,
                name,
                body,
            } => {
                let chain = Chain {
                    object,
                    id: *id,
                    name,
                    body,
                };
                self.optional(expr.pos, chain, true)
            }
            // `clearTimeout` returns nothing.
            ExprKind::Document { op, args } => self.document_call(expr.pos, *op, args),
            ExprKind::New { .. }
            | ExprKind::NewCollection { .. }
            | ExprKind::Math { .. }
            | ExprKind::NumberOp { .. } => self.value(expr, None),
            ExprKind::Apply { callee, args } => self.apply(expr.pos, callee, args),
            _ => self.call(expr),
        }
    }

    /// A call to a function, which may return nothing.
    pub(crate) fn call(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        if matches!(expr.kind, ExprKind::GenericCall { .. }) {
            return self.generic_call(expr);
        }
        let ExprKind::Call { callee, args } = &expr.kind else {
            unreachable!("the frontend only builds calls here");
        };
        if callee == "Array.isArray" {
            return self.is_array(expr.pos, args);
        }
        if callee == "toI32" {
            return self.conversion_to_i32(expr.pos, args);
        }
        let signature = self.signatures[callee].clone();
        let args = self.arguments(expr.pos, callee, &signature, args)?;
        Some(typed::Expr {
            ty: signature.return_type,
            kind: typed::ExprKind::Call {
                callee: callee.clone(),
                args,
            },
        })
    }

    /// The arguments of a call, checked against the parameter types, with the
    /// default values of those left out.
    pub(crate) fn arguments(
        &mut self,
        pos: Pos,
        callee: &str,
        signature: &Signature,
        args: &[ast::Expr],
    ) -> Option<Vec<typed::Expr>> {
        let expanded = self.spread_tuple(args)?;
        let args = expanded.as_deref().unwrap_or(args);
        if signature.rest {
            return self.arguments_with_rest(pos, callee, signature, args);
        }
        let params = &signature.params;
        let required = params.len() - signature.defaults.len();
        if !(required..=params.len()).contains(&args.len()) {
            if signature.defaults.is_empty() {
                self.wrong_argument_count(pos, callee, params.len(), args.len());
            } else {
                self.argument_range(pos, callee, args.len(), required, params.len());
            }
            // Still look for mistakes inside the arguments.
            for arg in args {
                self.value(arg, None);
            }
            return None;
        }
        // Check every argument before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .zip(params)
            .map(|(arg, param)| self.argument(arg, param))
            .collect();
        let defaults = signature.defaults[args.len() - required..]
            .iter()
            .zip(&params[args.len()..])
            .map(|(function, param)| {
                Some(typed::Expr {
                    ty: param.clone(),
                    kind: typed::ExprKind::Call {
                        callee: function.clone(),
                        args: Vec::new(),
                    },
                })
            });
        // A list of `Option`s becomes `None` if any item is `None`.
        checked.into_iter().chain(defaults).collect()
    }

    /// One argument. For a `never` parameter it may be of any type: `tsc` has seen
    /// that it is `never` here, and the call is never reached.
    fn argument(&mut self, arg: &ast::Expr, param: &Type) -> Option<typed::Expr> {
        if *param != Type::Never {
            return self.expect(arg, param);
        }
        let value = self.value(arg, None)?;
        Some(typed::Expr {
            ty: Type::Never,
            kind: value.kind,
        })
    }

    /// The arguments of a call of a function with `...rest: T[]`: those after the
    /// fixed ones are put in an array, which may also spread other lists.
    fn arguments_with_rest(
        &mut self,
        pos: Pos,
        callee: &str,
        signature: &Signature,
        args: &[ast::Expr],
    ) -> Option<Vec<typed::Expr>> {
        let fixed = signature.params.len() - 1;
        // The fixed parameters with a default may be left out.
        let required = fixed - signature.defaults.len();
        let given = args.len().min(fixed);
        let spread = |arg: &ast::Expr| matches!(arg.kind, ExprKind::Spread(_));
        if args.len() < required || args[..given].iter().any(spread) {
            let plural = if required == 1 { "" } else { "s" };
            let message = if args.len() < required {
                format!(
                    "`{callee}` expects at least {required} argument{plural}, found {}",
                    args.len()
                )
            } else {
                format!("`...` can only fill the rest parameter of `{callee}`")
            };
            self.fail::<()>(pos, message);
            for arg in args.iter().filter(|arg| !spread(arg)) {
                self.value(arg, None);
            }
            return None;
        }
        // Check every argument before giving up on any of them.
        let mut checked: Vec<Option<typed::Expr>> = args[..given]
            .iter()
            .zip(&signature.params)
            .map(|(arg, param)| self.argument(arg, param))
            .collect();
        // What is left out gets its default.
        let defaults = signature.defaults[given - required..]
            .iter()
            .zip(&signature.params[given..fixed]);
        for (function, param) in defaults {
            checked.push(Some(typed::Expr {
                ty: param.clone(),
                kind: typed::ExprKind::Call {
                    callee: function.clone(),
                    args: Vec::new(),
                },
            }));
        }
        checked.push(self.array_literal(
            pos,
            &args[given..],
            Some(&signature.params[fixed]),
            false,
        ));
        checked.into_iter().collect()
    }

    pub(crate) fn wrong_argument_count(
        &mut self,
        pos: Pos,
        callee: &str,
        expected: usize,
        found: usize,
    ) {
        let plural = if expected == 1 { "" } else { "s" };
        self.fail::<()>(
            pos,
            format!("`{callee}` expects {expected} argument{plural}, found {found}"),
        );
    }

    /// `Array.isArray(x)`: the type says. A value that may be an array or not
    /// is not a type tsrs has.
    fn is_array(&mut self, pos: Pos, args: &[ast::Expr]) -> Option<typed::Expr> {
        let [arg] = args else {
            self.wrong_argument_count(pos, "Array.isArray", 1, args.len());
            return None;
        };
        let checked = self.value(arg, None)?;
        let answer = match &checked.ty {
            Type::Array(..) | Type::Tuple(_) => true,
            Type::Union(_) | Type::Nullable(..) | Type::Tagged(_) => {
                let message = "`Array.isArray` needs a value whose type is one thing";
                return self.fail(pos, message);
            }
            _ => false,
        };
        Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::Boolean(answer),
        })
    }

    pub(crate) fn conversion_to_i32(
        &mut self,
        pos: Pos,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let [arg] = args else {
            self.wrong_argument_count(pos, "toI32", 1, args.len());
            return None;
        };
        let checked = self.value(arg, None)?;
        match &checked.ty {
            // Already an `i32`: nothing to convert.
            Type::I32 => Some(checked),
            Type::Number => Some(typed::Expr {
                ty: Type::I32,
                kind: typed::ExprKind::ToI32(Box::new(checked)),
            }),
            other => self.fail(
                arg.pos,
                format!("expected `number`, found `{}`", type_name(other)),
            ),
        }
    }
}

impl Checker {
    /// `f(a, ...pair)` with a tuple `pair` is `f(a, pair[0], pair[1])`. `Some(None)`
    /// if no argument is spread, and `None` after an error. The tuple must be a name,
    /// since it is read once for each item.
    fn spread_tuple(&mut self, args: &[ast::Expr]) -> Option<Option<Vec<ast::Expr>>> {
        let mut out = Vec::new();
        let mut found = false;
        for arg in args {
            let ExprKind::Spread(inner) = &arg.kind else {
                out.push(arg.clone());
                continue;
            };
            let Type::Tuple(members) = self.value(inner, None)?.ty else {
                // Left for the check of the arguments to explain.
                out.push(arg.clone());
                continue;
            };
            if !matches!(inner.kind, ExprKind::Variable { .. } | ExprKind::This) {
                let message =
                    "a tuple spread into a call must be a variable: write `const t = ...;` first";
                return self.fail(arg.pos, message);
            }
            found = true;
            for index in 0..members.len() {
                out.push(ast::Expr {
                    pos: arg.pos,
                    kind: ExprKind::Index {
                        object: inner.clone(),
                        index: Box::new(ast::Expr {
                            pos: arg.pos,
                            kind: ExprKind::Number(index as f64),
                        }),
                    },
                });
            }
        }
        Some(found.then_some(out))
    }
}
