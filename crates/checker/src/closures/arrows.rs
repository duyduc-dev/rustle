//! Arrow functions and the variables they capture.

use crate::closures::Context;
use crate::closures::is_call;
use crate::narrow;
use crate::state::Checker;
use crate::statements::always_returns_in;
use crate::typed;
use tsrs_frontend::ast::{self, BindingId, Type};

impl Checker {
    /// How to read or write this variable.
    pub(crate) fn variable_kind(&self, id: BindingId, name: &str) -> typed::ExprKind {
        if self.counters.contains(&id) {
            typed::ExprKind::Counter(name.to_string())
        } else if self.shared.contains(&id) {
            typed::ExprKind::SharedVariable(name.to_string())
        } else {
            typed::ExprKind::Variable(name.to_string())
        }
    }

    pub(crate) fn arrow(&mut self, arrow: &ast::Arrow, context: Context) -> Option<typed::Expr> {
        if self.building() && arrow.uses_this {
            return self.fail(
                arrow.pos,
                "`this` cannot be used until every field has a value",
            );
        }
        let types = self.param_types(arrow, &context.params);
        // What is written wins over what the place expects.
        let returns = arrow.return_type.clone().or(context.returns);
        // The arrow function has its own return type, and `return` inside one is
        // fine even in a constructor.
        let first = returns.clone().unwrap_or(Type::Void);
        let outer_return = std::mem::replace(&mut self.return_type, first);
        let outer_inferring = std::mem::replace(&mut self.inferring, returns.is_none());
        let outer_name =
            std::mem::replace(&mut self.function_name, "this arrow function".to_string());
        let outer_constructor = self.constructor.take();
        let outer_narrowed = self.narrowed.clone();
        // It may run later. Only variables that are never reassigned are still
        // what a check outside found them to be.
        // The closure may run when a top-level variable has changed.
        let mut forgotten = self.reassigned.clone();
        forgotten.extend(self.global_ids.values().copied());
        self.narrowed = narrow::without(&outer_narrowed, &forgotten);

        self.variables.extend(types.iter().flatten().cloned());
        let before = self.errors.len();
        let body = self.arrow_body(arrow, returns.as_ref());
        // A mistake kept the return type from being found, so nothing can be
        // said about what the function gives.
        let unknown = self.inferring && self.errors.len() > before;
        let returns = std::mem::replace(&mut self.return_type, outer_return);
        let complete = returns == Type::Void || always_returns_in(&self.exhaustive, &arrow.body);
        let help = self.missing_return_help(&arrow.body);

        self.inferring = outer_inferring;
        self.function_name = outer_name;
        self.constructor = outer_constructor;
        self.narrowed = outer_narrowed;

        if unknown {
            return None;
        }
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
            .map(|(id, name)| {
                // One whose value was wrong has no type, which has been reported.
                let ty = self.variables.get(id)?.clone();
                Some(typed::Capture {
                    name: name.clone(),
                    ty,
                    shared: self.shared.contains(id),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let types: Vec<Type> = types?.into_iter().map(|(_, ty)| ty).collect();
        let mut params = self.params(&arrow.params);
        for (param, ty) in params.iter_mut().zip(&types) {
            param.ty = ty.clone();
        }
        let ty = Type::Function {
            params: types,
            returns: Box::new(returns.clone()),
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Arrow(Box::new(typed::Arrow {
                id: arrow.id,
                line: arrow.pos.line,
                params,
                return_type: returns,
                body: body?,
                captures,
                uses_this: arrow.uses_this,
                weak_self: arrow.weak_self.clone(),
            })),
        })
    }

    /// The statements. Where nothing is wanted of `=> value`, it is only done,
    /// as in JS, where the value is then dropped.
    fn arrow_body(
        &mut self,
        arrow: &ast::Arrow,
        returns: Option<&Type>,
    ) -> Option<Vec<typed::Stmt>> {
        let dropped = match arrow.body.last().map(|last| &last.kind) {
            Some(ast::StmtKind::Return(Some(value)))
                if arrow.concise && returns == Some(&Type::Void) =>
            {
                value
            }
            _ => return Some(self.block(&arrow.body)),
        };
        // Before it, a destructured parameter is taken apart.
        let mut body = self.block(&arrow.body[..arrow.body.len() - 1]);
        // `x => total += x` where nothing is wanted: only the assignment is done.
        if let ast::ExprKind::Effect { effect, .. } = &dropped.kind {
            body.push(self.statement(effect)?);
            return Some(body);
        }
        if !is_call(dropped) {
            let message = "this arrow function returns nothing, so its body must do something";
            return self.fail(dropped.pos, message);
        }
        body.push(typed::Stmt {
            line: dropped.pos.line,
            kind: typed::StmtKind::Call(self.call_statement(dropped)?),
        });
        Some(body)
    }
}
