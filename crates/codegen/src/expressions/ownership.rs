//! Whether a value is borrowed, cloned or moved.

use crate::expressions::peek_layers;
use crate::expressions::{UNARY, precedence};
use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::statements::once_name;
use crate::types::is_copy;
use tsrs_checker::typed::{Expr, ExprKind};

impl Generator {
    /// An item of an array literal. Every closure has a type of its own, so a
    /// new one must say which function type it is meant as.
    pub(crate) fn array_item(&mut self, item: &Expr) -> String {
        match &item.kind {
            ExprKind::Arrow(_) | ExprKind::FunctionRef(_) => {
                let value = self.expression(item);
                format!("{value} as {}", self.type_text(&item.ty))
            }
            ExprKind::Wrap(inner) => format!("Some({})", self.array_item(inner)),
            _ => self.expression(item),
        }
    }

    /// A reference to a value, for code that only reads it.
    pub(crate) fn lent(&mut self, expr: &Expr) -> String {
        let local = match &expr.kind {
            ExprKind::Variable(_) => true,
            ExprKind::Global(name) => self.once.contains(name),
            _ => false,
        };
        if local {
            format!("&{}", self.borrowed(expr))
        } else if precedence(expr) < UNARY {
            // `&a + b` would borrow only `a`.
            format!("&({})", self.whole(expr))
        } else {
            format!("&{}", self.whole(expr))
        }
    }

    /// Comma-separated expressions.
    pub(crate) fn list(&mut self, items: &[Expr]) -> String {
        let items: Vec<String> = items.iter().map(|item| self.whole(item)).collect();
        items.join(", ")
    }

    /// A `&Rc<..>` to an object.
    pub(crate) fn reference(&mut self, expr: &Expr) -> String {
        // Taking an object out of a union already gives a reference.
        if let ExprKind::Convert(value) = &expr.kind
            && let Some(lent) = self.lent_object(value, &expr.ty)
        {
            return lent;
        }
        match &expr.kind {
            // In a method, `self` already is a reference.
            ExprKind::This if !self.this_is_local => "self".to_string(),
            // `&x as T` would take `x` as the reference.
            ExprKind::Upcast(_) => format!("&({})", self.borrowed(expr)),
            _ => format!("&{}", self.borrowed(expr)),
        }
    }

    /// A side of `==`. Both sides must have the same type, so an unwrapped value
    /// cannot be a reference to one.
    pub(crate) fn comparand(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Unwrap(_) => self.expression(expr),
            _ => self.borrowed(expr),
        }
    }

    /// An expression that is only read, so a variable needs no clone.
    pub(crate) fn borrowed(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::This if self.this_is_local => "this".to_string(),
            ExprKind::This => "self".to_string(),
            ExprKind::Variable(name) => rust_name(name),
            ExprKind::Global(name) if self.once.contains(name) => once_name(name),
            ExprKind::Convert(value) => match self.lent_object(value, &expr.ty) {
                Some(lent) => lent,
                None => self.expression(expr),
            },
            // `as_ref` looks inside the `Option` without taking the value out.
            ExprKind::Unwrap(inner) if !is_copy(&expr.ty) => {
                format!("{}{}", self.borrowed(inner), peek_layers(&inner.ty))
            }
            _ => self.expression(expr),
        }
    }

    /// One string made of these parts.
    pub(crate) fn joined(&mut self, parts: &[Expr]) -> String {
        if let [only] = parts {
            return self.expression(only);
        }
        self.need(Need::Str);
        let parts: Vec<String> = parts
            .iter()
            .map(|part| format!("&{}", self.borrowed(part)))
            .collect();
        format!("Str::concat(&[{}])", parts.join(", "))
    }

    pub(crate) fn wrap(&mut self, expr: &Expr, parens: bool) -> String {
        let text = self.expression(expr);
        if parens { format!("({text})") } else { text }
    }
}
