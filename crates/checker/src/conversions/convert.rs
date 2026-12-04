//! Converting a checked value.

use crate::conversions::as_element;
use crate::conversions::involves_union;
use crate::conversions::is_input_for;
use crate::conversions::is_readonly_view;
use crate::conversions::is_wider_text;
use crate::conversions::members_of;
use crate::conversions::retyped;
use crate::conversions::widen_text;
use crate::conversions::wrap;
use crate::diagnostics::null_help;
use crate::expressions::literal;
use crate::narrow::kinds_of;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Type};

/// Can every value of `from` be used as a `to`? An `i32` can be a `number`.
pub(crate) fn fits(from: &Type, to: &Type) -> bool {
    let (from_members, from_null) = members_of(from);
    let (to_members, to_null) = members_of(to);
    (from_null.is_none() || from_null == to_null)
        && from_members.iter().all(|member| {
            to_members.contains(member)
                || to_members.iter().any(|to| is_wider_text(member, to))
                || to_members.iter().any(|to| is_readonly_view(member, to))
                || (*member == Type::I32 && to_members.contains(&Type::Number))
        })
}

/// `expr` as a value of type `to`, which `fits` it.
pub(crate) fn converted(expr: typed::Expr, to: &Type) -> typed::Expr {
    // A union holds a `string`.
    let expr = if involves_union(to) {
        widen_text(expr)
    } else {
        expr
    };
    if expr.ty == *to {
        expr
    } else if is_wider_text(&expr.ty, to) || is_readonly_view(&expr.ty, to) {
        retyped(expr, to)
    } else if let Type::Nullable(inner, nothing) = to
        && **inner == expr.ty
    {
        wrap(expr, *nothing)
    } else if let Type::Nullable(inner, nothing) = to
        && (is_wider_text(&expr.ty, inner) || is_readonly_view(&expr.ty, inner))
    {
        wrap(retyped(expr, inner), *nothing)
    } else {
        typed::Expr {
            ty: to.clone(),
            kind: typed::ExprKind::Convert(Box::new(expr)),
        }
    }
}

/// Turns an `i32` expression into a `number` one.
pub(crate) fn widen(expr: typed::Expr) -> typed::Expr {
    let kind = match expr.kind {
        // A literal can simply be written as a `number`.
        typed::ExprKind::Integer(value) => typed::ExprKind::Number(f64::from(value)),
        kind => typed::ExprKind::Widen(Box::new(typed::Expr { ty: expr.ty, kind })),
    };
    typed::Expr {
        ty: Type::Number,
        kind,
    }
}

pub(crate) fn to_number(expr: typed::Expr) -> typed::Expr {
    if expr.ty == Type::I32 {
        widen(expr)
    } else {
        expr
    }
}

impl Checker {
    /// How to make a `number` an `i32`.
    fn whole_number_help(&self, expr: &ast::Expr) -> String {
        let convert = "convert with `toI32(...)`, which drops the fraction";
        match &expr.kind {
            ExprKind::Variable { id, name } if self.inferred_variables.contains(id) => format!(
                "`{name}` writes no type, so it is a `number`: declare it as `{name}: i32`, or \
                 {convert}"
            ),
            _ => convert.to_string(),
        }
    }

    /// Makes `checked`, which came from `expr`, a value of type `target`.
    pub(crate) fn convert(
        &mut self,
        expr: &ast::Expr,
        checked: typed::Expr,
        target: &Type,
    ) -> Option<typed::Expr> {
        if checked.ty == *target {
            return Some(checked);
        }
        // A call of a function that never returns fits anywhere.
        if checked.ty == Type::Never {
            return Some(checked);
        }
        // A member of an enum is the number or the text that it is: where one is
        // wanted, it fits.
        if let Type::Enum(name) = &checked.ty {
            let under = self.enum_underlying(name);
            if under == *target || (under == Type::I32 && *target == Type::Number) {
                let value = self.enum_as_value(checked);
                return self.convert(expr, value, target);
            }
        }
        if is_wider_text(&checked.ty, target) || is_readonly_view(&checked.ty, target) {
            return Some(retyped(checked, target));
        }
        // An input is an element, and in Rust the same type.
        if is_input_for(&checked.ty, target) {
            return Some(as_element(checked));
        }
        if checked.ty == Type::I32 && *target == Type::Number {
            return Some(widen(checked));
        }
        // An object of a class that extends `Error` is an `Error`.
        if *target == Type::Error && self.is_error_class(&checked.ty) {
            return Some(self.error_from(checked));
        }
        // A class is the interfaces it implements.
        if let (Type::Object(class), Type::Object(interface)) = (&checked.ty, target)
            && self
                .types
                .get(class)
                .is_some_and(|info| info.implements.contains(interface))
        {
            return Some(typed::Expr {
                ty: target.clone(),
                kind: typed::ExprKind::Upcast(Box::new(checked)),
            });
        }
        if checked.ty == Type::Number && *target == Type::I32 {
            return match literal(expr) {
                Some(value) if value.fract() != 0.0 => self.fail(
                    expr.pos,
                    format!("`{value}` is not a whole number, so it cannot be an `i32`"),
                ),
                Some(value) => self.fail_with_help(
                    expr.pos,
                    format!("`{value}` does not fit in an `i32`"),
                    "an `i32` ranges from -2147483648 to 2147483647",
                ),
                None => {
                    let help = self.whole_number_help(expr);
                    self.fail_with_help(expr.pos, "expected `i32`, found `number`", help)
                }
            };
        }
        let message = format!(
            "expected `{}`, found `{}`",
            type_name(target),
            type_name(&checked.ty)
        );
        if matches!(target, Type::Text(_)) && checked.ty == Type::String {
            if let ExprKind::String(units) = &expr.kind {
                let found = String::from_utf16_lossy(units);
                let target = type_name(target);
                return self.fail(expr.pos, format!("\"{found}\" is not one of `{target}`"));
            }
            let help = "only those texts fit: write one of them, after an `if` if need be";
            return self.fail_with_help(expr.pos, message, help);
        }
        if involves_union(&checked.ty) && !kinds_of(&checked.ty).is_disjoint(&kinds_of(target)) {
            return self.needs_narrowing(expr.pos, expr, message, Some(target));
        }
        if matches!(&checked.ty, Type::Nullable(inner, _) if **inner == *target) {
            let help = self
                .closure_help(expr)
                .unwrap_or_else(|| null_help(expr, &checked.ty));
            return self.fail_with_help(expr.pos, message, help);
        }
        if *target == Type::String {
            return self.fail_with_help(expr.pos, message, "use a template literal: `${...}`");
        }
        if matches!(
            (target, &checked.ty),
            (Type::Function { .. }, Type::Function { .. })
        ) {
            return self.fail_with_help(
                expr.pos,
                message,
                "the parameter and return types of a function must match exactly",
            );
        }
        if let (Type::Array(wanted, _), Type::Array(found, _)) = (target, &checked.ty) {
            if wanted == found {
                return self.fail_with_help(
                    expr.pos,
                    message,
                    "a `readonly` array cannot become one that can be changed: copy it with \
                     `.slice()`",
                );
            }
            return self.fail_with_help(
                expr.pos,
                message,
                "arrays are shared, not copied, so their element types must match exactly",
            );
        }
        self.fail(expr.pos, message)
    }
}
