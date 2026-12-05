//! Strings and values turned into text.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Pos, Type};

/// Can a value of this type be turned into a string?
pub(crate) fn has_text(ty: &Type) -> bool {
    match ty {
        // Empty, it is "null" or "undefined", as in JS.
        Type::Nullable(inner, _) => matches!(
            **inner,
            Type::String | Type::Text(_) | Type::Number | Type::I32 | Type::Boolean
        ),
        _ => matches!(
            ty,
            Type::String | Type::Number | Type::I32 | Type::Boolean | Type::Date
        ),
    }
}

pub(crate) fn string_literal(units: Vec<u16>) -> typed::Expr {
    typed::Expr {
        ty: Type::String,
        kind: typed::ExprKind::String(units),
    }
}

/// A string written in the source: one of the expected texts if it is among
/// them, and a `string` otherwise.
pub(crate) fn text_literal(units: &[u16], expected: Option<&Type>) -> typed::Expr {
    let mut literal = string_literal(units.to_vec());
    if let Some(ty @ Type::Text(texts)) = expected
        && texts
            .iter()
            .any(|text| text.encode_utf16().eq(units.iter().copied()))
    {
        literal.ty = ty.clone();
    }
    literal
}

/// Wraps a number or boolean in a conversion to string.
pub(crate) fn as_text(expr: typed::Expr) -> typed::Expr {
    if expr.ty == Type::String {
        expr
    } else if expr.ty == Type::Date {
        // What `String(date)` and `${date}` give in JavaScript.
        typed::Expr {
            ty: Type::String,
            kind: typed::ExprKind::DateGet {
                date: Box::new(expr),
                name: "toString".to_string(),
                args: Vec::new(),
            },
        }
    } else {
        typed::Expr {
            ty: Type::String,
            kind: typed::ExprKind::ToStr(Box::new(expr)),
        }
    }
}

/// Joins strings. Nested joins are flattened, so `a + b + c` is one operation,
/// and empty literals are dropped.
pub(crate) fn concat(parts: Vec<typed::Expr>) -> typed::Expr {
    let mut flat = Vec::new();
    for part in parts {
        match part.kind {
            typed::ExprKind::Concat(inner) => flat.extend(inner),
            typed::ExprKind::String(ref units) if units.is_empty() => {}
            _ => flat.push(part),
        }
    }
    match flat.len() {
        0 => string_literal(Vec::new()),
        1 => flat.remove(0),
        _ => typed::Expr {
            ty: Type::String,
            kind: typed::ExprKind::Concat(flat),
        },
    }
}

impl Checker {
    /// An object whose class or interface declares `toString(): string` is the
    /// text that gives, as in JS. Anything else is left as it is.
    pub(crate) fn with_to_string(&mut self, pos: Pos, expr: typed::Expr) -> Option<typed::Expr> {
        let Type::Object(name) = &expr.ty else {
            return Some(expr);
        };
        let has_it = self.types.get(name).is_some_and(|info| {
            info.methods.get("toString").is_some_and(|found| {
                found.signature.params.is_empty() && found.signature.return_type == Type::String
            })
        });
        if !has_it {
            return Some(expr);
        }
        let owner = name.clone();
        self.own_method_call(pos, expr, &owner, "toString", &[])
    }

    /// An expression turned into a string.
    pub(crate) fn text(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(expr, None)?;
        // A `never` value (what an `assertNever(x: never)` message is made of) is
        // never there to print: its text is empty.
        if checked.ty == Type::Never {
            return Some(string_literal(Vec::new()));
        }
        let checked = self.with_to_string(expr.pos, checked)?;
        let checked = self.enum_as_value(checked);
        let checked = self.list_as_text(expr.pos, checked)?;
        if !has_text(&checked.ty) {
            return self.no_text(expr.pos, &checked.ty);
        }
        Some(as_text(checked))
    }

    /// An array as text is its items joined with commas, as in JS: `join()`.
    pub(crate) fn list_as_text(&mut self, pos: Pos, expr: typed::Expr) -> Option<typed::Expr> {
        let Type::Array(element, _) = &expr.ty else {
            return Some(expr);
        };
        let element = (**element).clone();
        self.list_call(pos, expr, element, "toString", typed::ListMethod::Join, &[])
    }

    pub(crate) fn no_text<T>(&mut self, pos: Pos, ty: &Type) -> Option<T> {
        let message = format!("cannot turn `{}` into text", type_name(ty));
        if matches!(ty, Type::Nullable(..)) {
            return self.fail_with_help(pos, message, "give a fallback, such as `value ?? \"\"`");
        }
        if matches!(ty, Type::Union(_)) {
            return self.fail_with_help(pos, message, "use a template literal: `${...}`");
        }
        self.fail(pos, message)
    }

    /// A value in a template literal, where a union may stand as it is: every
    /// member has a text.
    pub(crate) fn in_template(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(expr, None)?;
        if checked.ty == Type::Never {
            return Some(string_literal(Vec::new()));
        }
        let checked = self.with_to_string(expr.pos, checked)?;
        let checked = self.enum_as_value(checked);
        let checked = self.list_as_text(expr.pos, checked)?;
        if !matches!(checked.ty, Type::Union(_)) && !has_text(&checked.ty) {
            return self.no_text(expr.pos, &checked.ty);
        }
        Some(as_text(checked))
    }

    pub(crate) fn template(
        &mut self,
        texts: &[Vec<u16>],
        values: &[ast::Expr],
    ) -> Option<typed::Expr> {
        // Check every value before giving up on any of them.
        let values: Vec<Option<typed::Expr>> =
            values.iter().map(|value| self.in_template(value)).collect();
        let mut parts = vec![string_literal(texts[0].clone())];
        for (value, text) in values.into_iter().zip(&texts[1..]) {
            parts.push(value?);
            parts.push(string_literal(text.clone()));
        }
        Some(concat(parts))
    }
}
