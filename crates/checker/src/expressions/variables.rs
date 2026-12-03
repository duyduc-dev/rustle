//! Reading variables, with what is known about them.

use crate::narrow::narrowed_type;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BindingId, ExprKind, Type};

impl Checker {
    /// A variable as its current type, which a check may have narrowed.
    pub(crate) fn read(&mut self, id: BindingId, name: &str) -> typed::Expr {
        let declared = self.variables[&id].clone();
        let variable = typed::Expr {
            ty: declared.clone(),
            kind: self.variable_kind(id, name),
        };
        self.narrowed_read(id, declared, variable)
    }

    /// A top-level variable, which a check may have narrowed too.
    pub(crate) fn read_global(&mut self, name: &str) -> Option<typed::Expr> {
        // Unknown if its first value was wrong, which has been reported.
        let declared = self.globals.get(name)?.clone();
        let variable = typed::Expr {
            ty: declared.clone(),
            kind: typed::ExprKind::Global(name.to_string()),
        };
        Some(match self.global_ids.get(name).copied() {
            Some(id) => self.narrowed_read(id, declared, variable),
            None => variable,
        })
    }

    /// `variable`, of the type `declared`, as what a check says it can hold.
    fn narrowed_read(
        &mut self,
        id: BindingId,
        declared: Type,
        variable: typed::Expr,
    ) -> typed::Expr {
        let Some(kinds) = self.narrowed.get(&id) else {
            return variable;
        };
        let ty = narrowed_type(&declared, kinds);
        if ty == declared {
            return variable;
        }
        let proved_present = matches!(&declared, Type::Nullable(inner, _) if **inner == ty);
        // A check of `instanceof`: the same object, as the class it was shown to be.
        let subject = match &declared {
            Type::Nullable(inner, _) => &**inner,
            other => other,
        };
        // An `Error` shown to be an object of a class: the same error, as it.
        if let (Type::Error, Type::Object(_)) = (subject, &ty) {
            return typed::Expr {
                ty,
                kind: typed::ExprKind::Downcast(Box::new(variable)),
            };
        }
        if let (Type::Object(interface), Type::Object(class)) = (subject, &ty)
            && interface != class
        {
            self.casts.insert((interface.clone(), class.clone()));
            return typed::Expr {
                ty,
                kind: typed::ExprKind::Downcast(Box::new(variable)),
            };
        }
        let variable = Box::new(variable);
        typed::Expr {
            ty,
            kind: if proved_present {
                typed::ExprKind::Unwrap(variable)
            } else {
                typed::ExprKind::Convert(variable)
            },
        }
    }

    /// Like `value`, but a variable keeps its declared type even if narrowed.
    pub(crate) fn raw(&mut self, expr: &ast::Expr, expected: Option<&Type>) -> Option<typed::Expr> {
        if self.gave_up_on(expr) {
            return None;
        }
        match &expr.kind {
            ExprKind::Variable { id, name } => Some(typed::Expr {
                ty: self.variables[id].clone(),
                kind: self.variable_kind(*id, name),
            }),
            ExprKind::Global(name) => Some(typed::Expr {
                ty: self.globals.get(name)?.clone(),
                kind: typed::ExprKind::Global(name.clone()),
            }),
            _ => self.value(expr, expected),
        }
    }

    /// `raw`, where `null` and `undefined` are treated alike.
    pub(crate) fn raw_either(
        &mut self,
        expr: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        match &expr.kind {
            ExprKind::Variable { .. } | ExprKind::Global(_) => self.raw(expr, expected),
            _ => self.either(expr, expected),
        }
    }
}
