//! Values that may be null, as Rust's `Option`.

use crate::generator::Generator;
use crate::types::is_copy;
use tsrs_checker::typed::{Expr, ExprKind, Type};

impl Generator {
    /// The value of something that is not null: the checker has proved it.
    pub(crate) fn unwrap_text(&mut self, inner: &Expr, ty: &Type) -> String {
        if is_copy(ty) {
            format!("{}.unwrap()", self.borrowed(inner))
        } else {
            format!("{}.unwrap()", self.expression(inner))
        }
    }

    /// `value === null`, or `!==` when `negated`.
    pub(crate) fn null_check(&mut self, value: &Expr, negated: bool) -> String {
        let test = if negated { "is_some" } else { "is_none" };
        format!("{}.{test}()", self.borrowed(value))
    }

    /// `left ?? right`. The closure `|| ...` runs only if `left` is `None`.
    pub(crate) fn coalesce_text(&mut self, left: &Expr, right: &Expr) -> String {
        let method = match right.ty {
            Type::Nullable(..) => "or_else",
            _ => "unwrap_or_else",
        };
        let left = self.expression(left);
        // `x ?? null` only says which "nothing" is meant, and Rust has one.
        if matches!(right.kind, ExprKind::Null) {
            return left;
        }
        format!("{left}.{method}(|| {})", self.expression(right))
    }
}
