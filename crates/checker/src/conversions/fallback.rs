//! The right side of `??`, and `??` where a union is involved.

use crate::conversions::PRIMITIVES;
use crate::conversions::converted;
use crate::conversions::fits;
use crate::conversions::members_of;
use crate::conversions::nothing_of;
use crate::conversions::nothing_written;
use crate::conversions::null;
use crate::conversions::without_null;
use crate::narrow::kinds_of;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Nothing, Type};

impl Checker {
    /// The right side of `??`. It may itself come to nothing, as in
    /// `a.get(k) ?? b.get(k) ?? 0`, where TS too needs the second `??`.
    pub(crate) fn fallback_side(&mut self, right: &ast::Expr, hint: &Type) -> Option<typed::Expr> {
        match &right.kind {
            ExprKind::MethodCall {
                object,
                method,
                args,
            } if matches!(method.as_str(), "at" | "get") => {
                self.method_before_fallback(right.pos, object, method, args)
            }
            _ => self.value(right, Some(hint)),
        }
    }

    /// The right side of `??`, which must fit `target`.
    pub(crate) fn fallback(
        &mut self,
        expr: &ast::Expr,
        checked: typed::Expr,
        target: &Type,
    ) -> Option<typed::Expr> {
        let plain = |ty: &Type| members_of(ty).0.iter().all(|m| PRIMITIVES.contains(m));
        let other_kind = !kinds_of(&checked.ty).is_subset(&kinds_of(target));
        if other_kind && plain(&checked.ty) && plain(target) {
            let message = format!(
                "expected `{}`, found `{}`",
                type_name(target),
                type_name(&checked.ty)
            );
            let help = "to allow both, give the result a union type, such as \
                        `const value: number | string = ...;`";
            return self.fail_with_help(expr.pos, message, help);
        }
        self.convert(expr, checked, target)
    }

    /// `??` where the result is a union: the one wanted here, or else the type
    /// of the left side.
    pub(crate) fn union_coalesce(
        &mut self,
        left: Option<typed::Expr>,
        right: &ast::Expr,
        inner: &Type,
        wanted: Option<&Type>,
    ) -> Option<typed::Expr> {
        let base = match wanted.map(without_null) {
            // The wanted type must be able to take the left side.
            Some(wanted) if fits(inner, wanted) => wanted.clone(),
            _ => inner.clone(),
        };
        let nullable = |nothing| Type::Nullable(Box::new(base.clone()), nothing);
        let (ty, right) = if let Some(written) = nothing_written(right) {
            (nullable(written), null(nullable(written)))
        } else {
            let checked = self.fallback_side(right, &base)?;
            let may_be = nullable(nothing_of(&checked.ty).unwrap_or(Nothing::Null));
            if fits(&checked.ty, &base) {
                (base.clone(), converted(checked, &base))
            } else if fits(&checked.ty, &may_be) {
                (may_be.clone(), converted(checked, &may_be))
            } else {
                (base.clone(), self.fallback(right, checked, &base)?)
            }
        };
        let left = left?;
        // What the left side may be instead of a value is what leads to the
        // right side, so only the result decides which it is.
        let kind = nothing_of(&ty).or_else(|| nothing_of(&left.ty));
        let left_type = nullable(kind.unwrap_or(Nothing::Null));
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Coalesce {
                left: Box::new(converted(left, &left_type)),
                right: Box::new(right),
            },
        })
    }
}
