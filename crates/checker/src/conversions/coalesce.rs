//! `??`.

use crate::conversions::as_element;
use crate::conversions::involves_union;
use crate::conversions::is_element;
use crate::conversions::nothing_of;
use crate::conversions::nothing_written;
use crate::conversions::null;
use crate::conversions::retyped;
use crate::conversions::text_for;
use crate::conversions::wants_text;
use crate::conversions::widen_nullable;
use crate::conversions::without_null;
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
                || (matches!(method.as_str(), "find" | "findLast")
                    && nothing_written(right).is_some()) =>
            {
                Some((object, method, args))
            }
            _ => None,
        };
        let checked_left = match may_be_nothing {
            Some((object, method, args)) => {
                let call = self.method_before_fallback(left.pos, object, method, args)?;
                // With `?? null` or `?? undefined`, the call alone is the result.
                if let Some(written) = nothing_written(right)
                    && is_search(&call)
                {
                    let found = without_null(&call.ty).clone();
                    return Some(retyped(call, &Type::Nullable(Box::new(found), written)));
                }
                // Otherwise it is an ordinary value that may be `null`, also
                // where the method is a class's own.
                Some(call)
            }
            None => self.raw(left, wanted.filter(|ty| wants_text(Some(ty)))),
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
        let checked_left = checked_left.map(|left| text_for(left, wanted));
        let inner = match checked_left.as_ref().map(|checked| &checked.ty) {
            Some(Type::Nullable(inner, _)) => (**inner).clone(),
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
        let (ty, checked_left, checked_right) = if let Some(written) = nothing_written(right) {
            let ty = Type::Nullable(Box::new(inner.clone()), written);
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
            } else if nothing_of(&checked.ty).is_some() && *without_null(&checked.ty) == inner {
                (checked.ty.clone(), checked_left, checked)
            } else if inner == Type::Number
                && nothing_of(&checked.ty).is_some()
                && *without_null(&checked.ty) == Type::I32
            {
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
}

/// Is this a `find` or an `at` of an array or a string, whose "nothing" is
/// already `null`?
fn is_search(call: &typed::Expr) -> bool {
    use typed::{ArrayMethod, CollectionMethod, ExprKind as Typed, ListMethod, StringMethod};
    matches!(
        call.kind,
        Typed::ArrayCall {
            method: ArrayMethod::Find | ArrayMethod::FindLast,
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
