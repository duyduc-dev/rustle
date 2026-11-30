//! `??`.

use crate::conversions::PRIMITIVES;
use crate::conversions::as_element;
use crate::conversions::converted;
use crate::conversions::fits;
use crate::conversions::involves_union;
use crate::conversions::is_element;
use crate::conversions::members_of;
use crate::conversions::null;
use crate::conversions::widen_nullable;
use crate::conversions::without_null;
use crate::narrow::kinds_of;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Type};

impl Checker {
    /// `left ?? right`
    pub(crate) fn coalesce(
        &mut self,
        left: &ast::Expr,
        right: &ast::Expr,
        wanted: Option<&Type>,
    ) -> Option<typed::Expr> {
        // `find` and `at` exist only here, where "nothing" becomes `null`. `find`
        // only where the fallback is `null` itself.
        let may_be_nothing = match &left.kind {
            ExprKind::MethodCall {
                object,
                method,
                args,
            } if matches!(method.as_str(), "at" | "get")
                || (method == "find" && matches!(right.kind, ExprKind::Null)) =>
            {
                Some((object, method, args))
            }
            _ => None,
        };
        let checked_left = match may_be_nothing {
            Some((object, method, args)) => {
                let call = self.method_before_fallback(left.pos, object, method, args)?;
                // With `?? null`, the call alone is the result.
                if matches!(right.kind, ExprKind::Null) && is_search(&call) {
                    return Some(call);
                }
                // Otherwise it is an ordinary value that may be `null`, also
                // where the method is a class's own.
                Some(call)
            }
            None => self.raw(left, None),
        };
        self.coalesce_checked(left, checked_left, right, wanted)
    }

    /// `??` once its left side has been checked.
    fn coalesce_checked(
        &mut self,
        left: &ast::Expr,
        checked_left: Option<typed::Expr>,
        right: &ast::Expr,
        wanted: Option<&Type>,
    ) -> Option<typed::Expr> {
        let inner = match checked_left.as_ref().map(|checked| &checked.ty) {
            Some(Type::Nullable(inner)) => (**inner).clone(),
            Some(other) => {
                let found = type_name(other);
                self.value(right, None);
                return self.fail(
                    left.pos,
                    format!("the left side of `??` is a `{found}`, which is never `null`"),
                );
            }
            None => {
                self.value(right, None);
                return None;
            }
        };
        let wanted = wanted.filter(|ty| involves_union(ty));
        if wanted.is_some() || involves_union(&inner) {
            return self.union_coalesce(checked_left, right, &inner, wanted);
        }
        let nullable = |ty: &Type| Type::Nullable(Box::new(ty.clone()));
        let (ty, checked_left, checked_right) = if matches!(right.kind, ExprKind::Null) {
            let ty = nullable(&inner);
            (ty.clone(), checked_left, null(ty))
        } else {
            let checked = self.fallback_side(right, &inner)?;
            let gives_number = *without_null(&checked.ty) == Type::Number;
            if inner == Type::I32 && gives_number {
                // An `i32` fallback to a `number` makes the whole thing a `number`.
                let ty = checked.ty.clone();
                let left = checked_left.map(|left| widen_nullable(left, &Type::Number));
                (ty, left, checked)
            } else if is_element(&inner)
                && is_element(&checked.ty)
                && *without_null(&checked.ty) != inner
            {
                // An input on one side and an element on the other: as in TS,
                // the result is an element.
                let checked = as_element(checked);
                (checked.ty.clone(), checked_left.map(as_element), checked)
            } else if checked.ty == nullable(&inner) {
                (checked.ty.clone(), checked_left, checked)
            } else if inner == Type::Number && checked.ty == nullable(&Type::I32) {
                let checked = widen_nullable(checked, &inner);
                (checked.ty.clone(), checked_left, checked)
            } else {
                let converted = self.fallback(right, checked, &inner)?;
                (inner, checked_left, converted)
            }
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Coalesce {
                left: Box::new(checked_left?),
                right: Box::new(checked_right),
            },
        })
    }

    /// The right side of `??`. It may itself come to nothing, as in
    /// `a.get(k) ?? b.get(k) ?? 0`, where TS too needs the second `??`.
    fn fallback_side(&mut self, right: &ast::Expr, hint: &Type) -> Option<typed::Expr> {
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
        let nullable = Type::Nullable(Box::new(base.clone()));
        let (ty, right) = if matches!(right.kind, ExprKind::Null) {
            (nullable.clone(), null(nullable.clone()))
        } else {
            let checked = self.fallback_side(right, &base)?;
            if fits(&checked.ty, &base) {
                (base.clone(), converted(checked, &base))
            } else if fits(&checked.ty, &nullable) {
                (nullable.clone(), converted(checked, &nullable))
            } else {
                (base.clone(), self.fallback(right, checked, &base)?)
            }
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Coalesce {
                left: Box::new(converted(left?, &nullable)),
                right: Box::new(right),
            },
        })
    }
}

/// Is this a `find` or an `at` of an array or a string, whose "nothing" is
/// already `null`?
fn is_search(call: &typed::Expr) -> bool {
    use typed::{ArrayMethod, CollectionMethod, ExprKind as Typed, ListMethod, StringMethod};
    matches!(
        call.kind,
        Typed::ArrayCall {
            method: ArrayMethod::Find,
            ..
        } | Typed::ListCall {
            method: ListMethod::At,
            ..
        } | Typed::CollectionCall {
            method: CollectionMethod::Get,
            ..
        } | Typed::StringCall {
            method: StringMethod::At,
            ..
        }
    )
}
