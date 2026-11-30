//! Questions about a type.

use tsrs_checker::typed::Type;

/// Values that Rust copies freely, with no `clone`.
pub(crate) fn is_copy(ty: &Type) -> bool {
    match ty {
        Type::Number | Type::I32 | Type::Boolean => true,
        Type::Nullable(inner) => is_copy(inner),
        Type::Union(members) => members.iter().all(is_copy),
        _ => false,
    }
}

/// An object, or an object that may be null.
pub(crate) fn is_object(ty: &Type) -> bool {
    match ty {
        Type::Object(_) => true,
        Type::Nullable(inner) => is_object(inner),
        _ => false,
    }
}
