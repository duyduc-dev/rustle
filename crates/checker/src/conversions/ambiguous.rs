//! A value that JavaScript may give as `null` or as `undefined`.

use crate::conversions::nothing_of;
use crate::typed::{self, ArrayMethod, CollectionMethod, ExprKind, ListMethod};
use tsrs_frontend::ast::{Nothing, Type};

/// Could JavaScript give either `null` or `undefined` here? Both are `None` in
/// Rust. So such a value may only be used where it makes no difference, as on
/// the left of `??`.
pub(crate) fn is_ambiguous(expr: &typed::Expr) -> bool {
    let may_be_null = |ty: &Type| nothing_of(ty) == Some(Nothing::Null);
    // An item that is `null`, or no item at all.
    let items_may_be_null =
        |array: &typed::Expr| matches!(&array.ty, Type::Array(item, _) if may_be_null(item));
    match &expr.kind {
        ExprKind::ArrayCall {
            object,
            method: ArrayMethod::Find | ArrayMethod::FindLast,
            ..
        }
        | ExprKind::ListCall {
            object,
            method: ListMethod::At,
            ..
        } => items_may_be_null(object),
        ExprKind::CollectionCall {
            object,
            method: CollectionMethod::Get,
            ..
        } => matches!(&object.ty, Type::Map(_, value) if may_be_null(value)),
        // The chain stops with `undefined`, and what follows may be `null`.
        ExprKind::Optional { body, .. } => may_be_null(&body.ty),
        _ => false,
    }
}
