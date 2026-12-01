//! Calling function values.

use crate::state::Checker;
use crate::state::Signature;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

impl Checker {
    /// A top-level function used as a value.
    pub(crate) fn function_value(&mut self, pos: Pos, name: &str) -> Option<typed::Expr> {
        let signature = &self.signatures[name];
        if signature.rest {
            let message =
                format!("`{name}` has a rest parameter, so it cannot be used as a value yet");
            return self.fail(pos, message);
        }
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
        if matches!(checked.ty, Type::Nullable(..)) {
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
            Type::Nullable(..) => {
                let message = format!("`{name}` may be `null`");
                let help = "copy it into a variable and check that first";
                return self.fail_with_help(pos, message, help);
            }
            _ => return self.fail(pos, format!("`{name}` is not a method")),
        };
        // A function type says nothing of default values: every argument is given.
        let signature = Signature {
            params,
            defaults: Vec::new(),
            rest: false,
            return_type: returns.clone(),
        };
        let args = self.arguments(pos, name, &signature, args)?;
        Some(typed::Expr {
            ty: returns,
            kind: typed::ExprKind::Apply {
                callee: Box::new(callee),
                args,
            },
        })
    }
}
