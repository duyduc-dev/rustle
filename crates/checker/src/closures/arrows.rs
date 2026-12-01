//! Arrow functions and the variables they capture.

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
}
