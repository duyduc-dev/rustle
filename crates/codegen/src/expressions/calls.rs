//! Calls of function values and methods.

use crate::generator::Generator;
use crate::objects;
use crate::throws::method_key;
use tsrs_checker::typed::{Expr, ExprKind, Type};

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
        let throws = matches!(&object.ty, Type::Object(owner)
            if self.throwers.contains(&method_key(owner, method)));
        let object = self.borrowed(object);
        let args = self.list(args);
        let call = format!("{object}.{}({args})", objects::method_name(method));
        if throws { self.escaping(call) } else { call }
    }
}
