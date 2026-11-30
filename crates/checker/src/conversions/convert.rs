//! Converting a checked value.

use crate::conversions::as_element;
use crate::conversions::involves_union;
use crate::conversions::is_input_for;
use crate::conversions::members_of;
use crate::conversions::wrap;
use crate::diagnostics::null_help;
use crate::expressions::literal;
use crate::narrow::kinds_of;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Type};

/// Can every value of `from` be used as a `to`? An `i32` can be a `number`.
pub(crate) fn fits(from: &Type, to: &Type) -> bool {
    let (from_members, from_null) = members_of(from);
    let (to_members, to_null) = members_of(to);
    (to_null || !from_null)
        && from_members.iter().all(|member| {
            to_members.contains(member)
                || (*member == Type::I32 && to_members.contains(&Type::Number))
        })
}

/// `expr` as a value of type `to`, which `fits` it.
pub(crate) fn converted(expr: typed::Expr, to: &Type) -> typed::Expr {
    if expr.ty == *to {
        expr
    } else if matches!(to, Type::Nullable(inner) if **inner == expr.ty) {
        wrap(expr)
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
        // An input is an element, and in Rust the same type.
        if is_input_for(&checked.ty, target) {
            return Some(as_element(checked));
        }
        // An input is an element, and in Rust the same type.
        if is_input_for(&checked.ty, target) {
            return Some(as_element(checked));
        }
        if checked.ty == Type::I32 && *target == Type::Number {
            return Some(widen(checked));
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
                None => self.fail_with_help(
                    expr.pos,
                    "expected `i32`, found `number`",
                    "convert with `toI32(...)`, which drops the fraction",
                ),
            };
        }
        let message = format!(
            "expected `{}`, found `{}`",
            type_name(target),
            type_name(&checked.ty)
        );
        if involves_union(&checked.ty) && !kinds_of(&checked.ty).is_disjoint(&kinds_of(target)) {
            return self.needs_narrowing(expr.pos, expr, message, Some(target));
        }
        if matches!(&checked.ty, Type::Nullable(inner) if **inner == *target) {
            let help = self.closure_help(expr).unwrap_or_else(|| null_help(expr));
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
        if matches!((target, &checked.ty), (Type::Array(_), Type::Array(_))) {
            return self.fail_with_help(
                expr.pos,
                message,
                "arrays are shared, not copied, so their element types must match exactly",
            );
        }
        self.fail(expr.pos, message)
    }
}
