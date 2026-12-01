//! What an arrow function that writes no types learns from where it stands.

use crate::conversions::without_null;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BindingId, Type};

/// What the place an arrow function is written in says about it.
#[derive(Default)]
pub(crate) struct Context {
    /// The types of the parameters it is given, in order.
    pub(crate) params: Vec<Type>,
    /// What it must return, if that is known.
    pub(crate) returns: Option<Type>,
}

impl Context {
    /// What a place that wants a value of this type says.
    pub(crate) fn of(expected: Option<&Type>) -> Context {
        match expected.map(without_null) {
            Some(Type::Function { params, returns }) => Context {
                params: params.clone(),
                returns: Some((**returns).clone()),
            },
            _ => Context::default(),
        }
    }
}

impl Checker {
    /// A callback, which an arrow function written here learns its types from.
    pub(crate) fn callback(&mut self, expr: &ast::Expr, context: Context) -> Option<typed::Expr> {
        match &expr.kind {
            ast::ExprKind::Arrow(arrow) => self.arrow(arrow, context),
            _ => self.value(expr, None),
        }
    }

    /// The type of each parameter: as written, or else what the place gives. A
    /// parameter that neither says counts as failed, and `None` is returned.
    pub(crate) fn param_types(
        &mut self,
        arrow: &ast::Arrow,
        given: &[Type],
    ) -> Option<Vec<(BindingId, Type)>> {
        let mut types = Vec::new();
        let mut known = true;
        for (at, param) in arrow.params.iter().enumerate() {
            if !arrow.untyped.contains(&param.id) {
                types.push((param.id, param.ty.clone()));
            } else if let Some(ty) = given.get(at) {
                types.push((param.id, ty.clone()));
            } else {
                // A destructured parameter has a name of tsrs's own.
                let what = match param.name.starts_with("__") {
                    true => "this parameter".to_string(),
                    false => format!("`{}`", param.name),
                };
                let message = format!("cannot tell the type of {what}: nothing here says it");
                self.fail_with_help::<()>(arrow.pos, message, "write it: `(x: number) => ...`");
                self.failed.insert(param.id);
                // Some uses look the variable up before asking whether it failed.
                self.variables.insert(param.id, Type::Void);
                known = false;
            }
        }
        if !known {
            self.variables.extend(types);
            return None;
        }
        Some(types)
    }
}
