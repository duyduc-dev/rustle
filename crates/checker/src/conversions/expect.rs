//! An expression that must have a certain type.

use crate::conversions::as_element;
use crate::conversions::converted;
use crate::conversions::fits;
use crate::conversions::involves_union;
use crate::conversions::is_input_for;
use crate::conversions::is_readonly_view;
use crate::conversions::is_wider_text;
use crate::conversions::nothing_for;
use crate::conversions::nothing_of;
use crate::conversions::nothing_written;
use crate::conversions::retyped;
use crate::conversions::takes;
use crate::conversions::widen_nullable;
use crate::conversions::without_null;
use crate::conversions::wrap;
use crate::dom::as_input_query;
use crate::expressions::Branches;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Nothing, Pos, Type};

impl Checker {
    /// An expression that must have type `target`, converting `i32` to `number`
    /// if needed.
    pub(crate) fn expect(&mut self, expr: &ast::Expr, target: &Type) -> Option<typed::Expr> {
        if self.gave_up_on(expr) {
            return None;
        }
        // `JSON.parse` makes the whole target, `null` included.
        if let ExprKind::Console {
            method: ast::ConsoleMethod::Parse,
            args,
        } = &expr.kind
        {
            return self.json_parse(expr.pos, args, Some(target));
        }
        // Each side of `? :` must fit the target by itself.
        if let ExprKind::Conditional {
            condition,
            then_value,
            else_value,
        } = &expr.kind
        {
            let branches = Branches {
                condition,
                then_value,
                else_value,
            };
            return self.conditional_as(branches, target);
        }
        if involves_union(target) || self.is_union_variable(expr) {
            return self.expect_union(expr, target);
        }
        if let Type::Nullable(inner, _) = target {
            return self.expect_nullable(expr, inner, target);
        }
        if let Some(written) = nothing_written(expr) {
            return self.cannot_be(expr.pos, target, written);
        }
        let checked = self.value(expr, Some(target))?;
        self.convert(expr, checked, target)
    }

    pub(crate) fn cannot_be<T>(&mut self, pos: Pos, target: &Type, written: Nothing) -> Option<T> {
        let wanted = type_name(target);
        let word = written.word();
        let message = format!("`{wanted}` cannot be `{word}`");
        let help = match nothing_of(target) {
            Some(other) => format!("write `{}`", other.word()),
            None => format!("declare it as `{wanted} | {word}`"),
        };
        self.fail_with_help(pos, message, help)
    }

    pub(crate) fn is_union_variable(&self, expr: &ast::Expr) -> bool {
        matches!(&expr.kind, ExprKind::Variable { id, .. } if involves_union(&self.variables[id]))
    }

    /// `expect`, where the value or the place it goes is a union.
    pub(crate) fn expect_union(&mut self, expr: &ast::Expr, target: &Type) -> Option<typed::Expr> {
        if let Some(written) = nothing_written(expr) {
            if nothing_of(target).is_some_and(|nothing| takes(nothing, written)) {
                return Some(nothing_for(target, written));
            }
            return self.cannot_be(expr.pos, target, written);
        }
        // A variable of exactly this type is handed over as it is.
        if let ExprKind::Variable { id, .. } = &expr.kind
            && self.variables[id] == *target
        {
            return self.raw(expr, None);
        }
        let checked = self.value(expr, Some(target))?;
        if fits(&checked.ty, target) {
            return Some(converted(checked, target));
        }
        self.convert(expr, checked, target)
    }

    /// A value for a place of type `T | null` or `T | undefined`.
    pub(crate) fn expect_nullable(
        &mut self,
        expr: &ast::Expr,
        inner: &Type,
        target: &Type,
    ) -> Option<typed::Expr> {
        let nothing = nothing_of(target).expect("the caller has seen it");
        if let Some(written) = nothing_written(expr) {
            if takes(nothing, written) {
                return Some(nothing_for(target, written));
            }
            return self.cannot_be(expr.pos, target, written);
        }
        // An element past the end of a list is `undefined`, where that is wanted.
        let wanted = match expr.kind {
            ExprKind::Index { .. } if nothing == Nothing::Undefined => target,
            _ => inner,
        };
        let mut checked = self.raw(expr, Some(wanted))?;
        // A `T | null | undefined` that a check has narrowed to one half.
        if nothing_of(&checked.ty) == Some(Nothing::Both) && nothing != Nothing::Both {
            checked = self.value(expr, Some(wanted))?;
        }
        let checked = as_input_query(checked, inner);
        if checked.ty == *target {
            return Some(checked);
        }
        if let Some(other) = nothing_of(&checked.ty) {
            // A `T | null` or `T | undefined` goes into a `T | null | undefined`.
            if nothing == Nothing::Both
                && other != Nothing::Both
                && *without_null(&checked.ty) == *inner
            {
                return Some(typed::Expr {
                    ty: target.clone(),
                    kind: typed::ExprKind::Convert(Box::new(checked)),
                });
            }
            if other != nothing {
                let message = format!(
                    "expected `{}`, found `{}`",
                    type_name(target),
                    type_name(&checked.ty)
                );
                let help = format!("give it a fallback: `?? {}`", nothing.word());
                return self.fail_with_help(expr.pos, message, help);
            }
            if is_wider_text(&checked.ty, target) || is_readonly_view(&checked.ty, target) {
                return Some(retyped(checked, target));
            }
            if is_input_for(&checked.ty, target) {
                return Some(as_element(checked));
            }
            if *inner == Type::Number && without_null(&checked.ty) == &Type::I32 {
                return Some(widen_nullable(checked, inner));
            }
        }
        let converted = self.convert(expr, checked, inner)?;
        Some(wrap(converted, nothing))
    }
}
