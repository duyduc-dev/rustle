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
        let Some(kinds) = self.narrowed.get(&id) else {
            return variable;
        };
        let ty = narrowed_type(&declared, kinds);
        if ty == declared {
            return variable;
        }
        let proved_present = matches!(&declared, Type::Nullable(inner, _) if **inner == ty);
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
            ExprKind::Variable { .. } => self.raw(expr, expected),
            _ => self.either(expr, expected),
        }
    }
}
