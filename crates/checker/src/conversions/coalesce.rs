//! `??`.

use crate::conversions::as_element;
use crate::conversions::collapse;
use crate::conversions::involves_union;
use crate::conversions::is_ambiguous;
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
use tsrs_frontend::ast::{self, Type};

impl Checker {
    /// `left ?? right`
    pub(crate) fn coalesce(
        &mut self,
        left: &ast::Expr,
        right: &ast::Expr,
        wanted: Option<&Type>,
    ) -> Option<typed::Expr> {
        let hint = wanted.filter(|ty| wants_text(Some(ty)));
        // `r[key] ?? 0` asks whether the key is there, even inside `for (const key in r)`.
        self.reading_nullable = matches!(left.kind, ast::ExprKind::Index { .. });
        let checked_left = self.raw_either(left, hint);
        self.reading_nullable = false;
        // `find(...) ?? null` and the like: the search alone is the result, its
        // "nothing" being what is asked for.
        if let Some(written) = nothing_written(right)
            && let Some(call) = &checked_left
            && is_search(call)
            && !is_ambiguous(call)
        {
            let found = without_null(&call.ty).clone();
            let ty = Type::Nullable(Box::new(found), written);
            return checked_left.map(|call| retyped(call, &ty));
        }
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
        let checked_left = checked_left.map(|left| collapse(text_for(left, wanted)));
        let inner = match checked_left.as_ref().map(|checked| &checked.ty) {
            Some(Type::Nullable(inner, _)) => (**inner).clone(),
            Some(other) => {
                let found = type_name(other);
                self.look_inside(right);
                return self.fail(
                    left.pos,
                    format!("the left side of `??` is a `{found}`, which is never `null`"),
                );
            }
            None => {
                self.look_inside(right);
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
            let checked = self.value(right, Some(&inner))?;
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

    /// Looks for mistakes in the right side where the left one has some. A
    /// `null` on its own would only add a false one.
    fn look_inside(&mut self, right: &ast::Expr) {
        if nothing_written(right).is_none() {
            self.value(right, None);
        }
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
