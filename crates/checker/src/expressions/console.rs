//! `console.log`.

use crate::conversions::null;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Type};

impl Checker {
    /// Any value can be printed.
    pub(crate) fn log(&mut self, args: &[ast::Expr]) -> Option<typed::Expr> {
        // Every argument is checked before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .map(|arg| match arg.kind {
                // Printed as `null`, whatever type it is said to be.
                ExprKind::Null => Some(null(Type::Nullable(Box::new(Type::Number)))),
                _ => self.value(arg, None),
            })
            .collect();
        let args = checked.into_iter().collect::<Option<Vec<_>>>()?;
        Some(typed::Expr {
            ty: Type::Void,
            kind: typed::ExprKind::Log(args),
        })
    }
}
