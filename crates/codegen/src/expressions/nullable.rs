//! Values that may be null, as Rust's `Option`.

use crate::generator::Generator;
use crate::types::is_copy;
use tsrs_checker::typed::{Expr, ExprKind, Nothing, Type};

/// `.unwrap()` for each `Option` layer a value of this type has.
pub(crate) fn unwrap_layers(ty: &Type) -> &'static str {
    match ty {
        Type::Nullable(_, Nothing::Both) => ".unwrap().unwrap()",
        _ => ".unwrap()",
    }
}

/// `.as_ref().unwrap()` for each layer: looks inside without taking out.
pub(crate) fn peek_layers(ty: &Type) -> &'static str {
    match ty {
        Type::Nullable(_, Nothing::Both) => ".as_ref().unwrap().as_ref().unwrap()",
        _ => ".as_ref().unwrap()",
    }
}

impl Generator {
    /// The value of something that is not null: the checker has proved it.
    pub(crate) fn unwrap_text(&mut self, inner: &Expr, ty: &Type) -> String {
        // A `T | null | undefined` has two layers to take off.
        let layers = unwrap_layers(&inner.ty);
        if is_copy(ty) {
            format!("{}{layers}", self.borrowed(inner))
        } else {
            format!("{}{layers}", self.expression(inner))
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
        // A call that never returns may throw, which a closure cannot pass on.
        if right.ty == Type::Never {
            let (left, right) = (self.expression(left), self.expression(right));
            return format!("match {left} {{ Some(__value) => __value, None => {right} }}");
        }
        let left = self.expression(left);
        // `x ?? null` only says which "nothing" is meant, and Rust has one.
        if matches!(right.kind, ExprKind::Null) {
            return left;
        }
        format!("{left}.{method}(|| {})", self.expression(right))
    }
}
