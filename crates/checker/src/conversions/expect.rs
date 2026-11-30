//! An expression that must have a certain type.

use crate::conversions::as_element;
use crate::conversions::converted;
use crate::conversions::fits;
use crate::conversions::involves_union;
use crate::conversions::is_input_for;
use crate::conversions::is_wider_text;
use crate::conversions::null;
use crate::conversions::retyped;
use crate::conversions::wrap;
use crate::dom::as_input_query;
use crate::expressions::Branches;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

impl Checker {
    /// An expression that must have type `target`, converting `i32` to `number`
    /// if needed.
    pub(crate) fn expect(&mut self, expr: &ast::Expr, target: &Type) -> Option<typed::Expr> {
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
        if let Type::Nullable(inner) = target {
            return self.expect_nullable(expr, inner, target);
        }
        if matches!(expr.kind, ExprKind::Null) {
            return self.cannot_be_null(expr.pos, target);
        }
        let checked = self.value(expr, Some(target))?;
        self.convert(expr, checked, target)
    }

    pub(crate) fn cannot_be_null<T>(&mut self, pos: Pos, target: &Type) -> Option<T> {
        let wanted = type_name(target);
        self.fail_with_help(
            pos,
            format!("`{wanted}` cannot be `null`"),
            format!("declare it as `{wanted} | null`"),
        )
    }

    pub(crate) fn is_union_variable(&self, expr: &ast::Expr) -> bool {
        matches!(&expr.kind, ExprKind::Variable { id, .. } if involves_union(&self.variables[id]))
    }

    /// `expect`, where the value or the place it goes is a union.
    pub(crate) fn expect_union(&mut self, expr: &ast::Expr, target: &Type) -> Option<typed::Expr> {
        match &expr.kind {
            ExprKind::Null if matches!(target, Type::Nullable(_)) => {
                return Some(null(target.clone()));
            }
            ExprKind::Null => return self.cannot_be_null(expr.pos, target),
            // A variable of exactly this type is handed over as it is.
            ExprKind::Variable { id, .. } if self.variables[id] == *target => {
                return self.raw(expr, None);
            }
            _ => {}
        }
        let checked = self.value(expr, Some(target))?;
        if fits(&checked.ty, target) {
            return Some(converted(checked, target));
        }
        self.convert(expr, checked, target)
    }

    /// A value for a place of type `T | null`.
    pub(crate) fn expect_nullable(
        &mut self,
        expr: &ast::Expr,
        inner: &Type,
        target: &Type,
    ) -> Option<typed::Expr> {
        if matches!(expr.kind, ExprKind::Null) {
            return Some(null(target.clone()));
        }
        let checked = as_input_query(self.raw(expr, Some(inner))?, inner);
        if checked.ty == *target {
            return Some(checked);
        }
        if matches!(checked.ty, Type::Nullable(_)) && is_wider_text(&checked.ty, target) {
            return Some(retyped(checked, target));
        }
        if matches!(checked.ty, Type::Nullable(_)) && is_input_for(&checked.ty, target) {
            return Some(as_element(checked));
        }
        if *inner == Type::Number && checked.ty == Type::Nullable(Box::new(Type::I32)) {
            return Some(typed::Expr {
                ty: target.clone(),
                kind: typed::ExprKind::WidenNullable(Box::new(checked)),
            });
        }
        let converted = self.convert(expr, checked, inner)?;
        Some(wrap(converted))
    }
}
