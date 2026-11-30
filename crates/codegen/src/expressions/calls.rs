//! Calls of function values and methods.

use crate::generator::Generator;
use crate::objects;
use tsrs_checker::typed::{Expr, ExprKind};

impl Generator {
    /// A call of a function value.
    pub(crate) fn apply_text(&mut self, callee: &Expr, args: &[Expr]) -> String {
        let function = self.borrowed(callee);
        // A closure written in place needs parentheses to be called.
        let function = match callee.kind {
            ExprKind::Arrow(_) | ExprKind::FunctionRef(_) => format!("({function})"),
            _ => function,
        };
        format!("{function}({})", self.list(args))
    }

    pub(crate) fn method_call_text(
        &mut self,
        object: &Expr,
        method: &str,
        args: &[Expr],
    ) -> String {
        let object = self.borrowed(object);
        let args = self.list(args);
        format!("{object}.{}({args})", objects::method_name(method))
    }
}
