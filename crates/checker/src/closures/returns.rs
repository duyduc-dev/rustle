//! The return type of an arrow function that writes none and that nothing
//! asks anything of: what its first `return` gives, by the rule for variables.

use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Type};

/// Is this one of the expressions that may give nothing at all?
pub(crate) fn is_call(expr: &ast::Expr) -> bool {
    matches!(
        expr.kind,
        ExprKind::Call { .. }
            | ExprKind::GenericCall { .. }
            | ExprKind::MethodCall { .. }
            | ExprKind::GenericMethodCall { .. }
            | ExprKind::Apply { .. }
            | ExprKind::Document { .. }
            | ExprKind::Console { .. }
            | ExprKind::Optional { .. }
    )
}

impl Checker {
    /// As `returned_value`, while the return type is still to be found.
    pub(crate) fn first_return(
        &mut self,
        value: Option<&ast::Expr>,
    ) -> Option<Option<typed::Expr>> {
        let Some(value) = value else {
            self.inferring = false;
            return Some(None);
        };
        if matches!(value.kind, ExprKind::Null | ExprKind::Undefined) {
            let message = "cannot tell what this arrow function returns from this value";
            let help = "write the return type, such as `(): string | null => ...`";
            return self.fail_with_help(value.pos, message, help);
        }
        // `log(x)` returns nothing, which only some calls do.
        let nothing = match is_call(value) {
            true => Some(self.call_statement(value)?).filter(|call| call.ty == Type::Void),
            false => None,
        };
        let checked = match nothing {
            Some(call) => call,
            None => self.inferred(value, false)?,
        };
        self.return_type = checked.ty.clone();
        self.inferring = false;
        Some(Some(checked))
    }
}
