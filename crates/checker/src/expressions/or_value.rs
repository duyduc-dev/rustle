//! `a || b` as a value: `a` if it counts as true, and else `b`.

use crate::conversions::{collapse, nothing_of, nothing_written, null, widen_text, without_null};
use crate::expressions::{common_type, fitted};
use crate::narrow;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, Pos, Type};

/// The name the generated code gives the left side while asking about it.
const LEFT: &str = "__left";

impl Checker {
    pub(crate) fn or_value(
        &mut self,
        pos: Pos,
        left: &ast::Expr,
        right: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let facts = self.facts(left);
        // Both `null` and `undefined` are false, so either will do.
        let mut first = collapse(self.either(left, expected)?);
        let both_boolean = first.ty == Type::Boolean;
        let before = self.narrowed.clone();
        self.narrowed = narrow::both(&before, &facts.when_false);
        let base = without_null(&first.ty).clone();
        // `a || null` makes what is false into `null`.
        let second = match nothing_written(right) {
            Some(nothing) => Some(null(Type::Nullable(Box::new(base.clone()), nothing))),
            None => self.value(right, Some(&base)),
        };
        self.narrowed = before;
        let mut second = second?;
        if both_boolean && second.ty == Type::Boolean {
            return Some(typed::Expr {
                ty: Type::Boolean,
                kind: typed::ExprKind::Binary {
                    op: BinaryOp::Or,
                    left: Box::new(first),
                    right: Box::new(second),
                },
            });
        }
        if matches!(base, Type::Union(_)) {
            let message = format!("a condition cannot be a `{}`", type_name(&first.ty));
            return self.needs_narrowing(left.pos, left, message, None);
        }
        // Two texts that are not the same are two strings.
        if without_null(&first.ty) != without_null(&second.ty) {
            first = widen_text(first);
            second = widen_text(second);
        }
        // What is kept of the left side is there: only the right one may not be.
        let present = without_null(&first.ty).clone();
        let wanted = match nothing_of(&second.ty) {
            Some(nothing) => Type::Nullable(Box::new(without_null(&second.ty).clone()), nothing),
            None => second.ty.clone(),
        };
        let Some(ty) = common_type(&present, &wanted) else {
            let message = format!(
                "the two sides of `||` have different types, `{}` and `{}`",
                type_name(&first.ty),
                type_name(&second.ty)
            );
            return self.fail(pos, message);
        };
        let held = typed::Expr {
            ty: first.ty.clone(),
            kind: typed::ExprKind::Variable(LEFT.to_string()),
        };
        let kept = match &first.ty {
            Type::Nullable(..) => typed::Expr {
                ty: present,
                kind: typed::ExprKind::Unwrap(Box::new(held)),
            },
            _ => held,
        };
        Some(typed::Expr {
            ty: ty.clone(),
            kind: typed::ExprKind::Or {
                left: Box::new(first),
                kept: Box::new(fitted(kept, &ty)),
                right: Box::new(fitted(second, &ty)),
            },
        })
    }
}
