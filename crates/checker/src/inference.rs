//! The type of a variable that writes none: that of its first value, as in
//! TypeScript. One difference: a whole number makes it a `number`, never an
//! `i32`, which a variable is only when written so.

use crate::conversions::{widen, widen_text};
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Type};

impl Checker {
    /// `value`, as a variable declared without a type gets it.
    pub(crate) fn inferred(&mut self, value: &ast::Expr, constant: bool) -> Option<typed::Expr> {
        match &value.kind {
            ExprKind::Null | ExprKind::Undefined => {
                let message = "cannot tell the type of the variable from this value";
                let help = "write the type, such as `: string | null`";
                return self.fail_with_help(value.pos, message, help);
            }
            ExprKind::Array(elements) if !elements.is_empty() => {
                return self.array_literal(value.pos, elements, None, true);
            }
            _ => {}
        }
        // A `const` made of literal texts can only ever be one of them.
        if constant && let Some(texts) = literal_texts(value) {
            return self.expect(value, &Type::Text(texts));
        }
        let checked = self.exact(value, None)?;
        // A `let` that starts as a literal text, perhaps by way of a `const`,
        // may be given any string later.
        if !constant && self.is_literal_text(value) {
            return Some(widen_text(checked));
        }
        Some(whole_as_number(checked))
    }

    /// Is this a literal text, or a `const` that was declared as one?
    pub(crate) fn is_literal_text(&self, value: &ast::Expr) -> bool {
        match &value.kind {
            ExprKind::Variable { id, .. } => self.literal_variables.contains(id),
            ExprKind::Global(name) => self.literal_globals.contains(name),
            _ => literal_texts(value).is_some(),
        }
    }
}

/// The texts, in order, if the expression is one of some literal texts.
fn literal_texts(value: &ast::Expr) -> Option<Vec<String>> {
    let mut texts = match &value.kind {
        // Text with half of a surrogate pair is no `String` in Rust.
        ExprKind::String(units) => vec![String::from_utf16(units).ok()?],
        ExprKind::Template { texts, values } if values.is_empty() => {
            vec![String::from_utf16(&texts[0]).ok()?]
        }
        ExprKind::Conditional {
            then_value,
            else_value,
            ..
        } => {
            let mut either = literal_texts(then_value)?;
            either.extend(literal_texts(else_value)?);
            either
        }
        _ => return None,
    };
    texts.sort();
    texts.dedup();
    Some(texts)
}

/// An `i32`, or one that may be missing, as a `number`.
fn whole_as_number(expr: typed::Expr) -> typed::Expr {
    match &expr.ty {
        Type::I32 => widen(expr),
        Type::Nullable(inner, nothing) if **inner == Type::I32 => typed::Expr {
            ty: Type::Nullable(Box::new(Type::Number), *nothing),
            kind: typed::ExprKind::WidenNullable(Box::new(expr)),
        },
        _ => expr,
    }
}
