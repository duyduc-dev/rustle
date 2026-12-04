//! Questions about a type.

use tsrs_checker::typed::Type;

/// Values that Rust copies freely, with no `clone`.
pub(crate) fn is_copy(ty: &Type) -> bool {
    match ty {
        Type::Number | Type::I32 | Type::Boolean => true,
        Type::Nullable(inner, _) => is_copy(inner),
        Type::Union(members) => members.iter().all(is_copy),
        _ => false,
    }
}

/// An object, or an object that may be null.
/// A function value, which compares by identity too.
pub(crate) fn is_function(ty: &Type) -> bool {
    match ty {
        Type::Function { .. } => true,
        Type::Nullable(inner, _) => is_function(inner),
        _ => false,
    }
}

pub(crate) fn is_object(ty: &Type) -> bool {
    match ty {
        Type::Object(_) => true,
        Type::Nullable(inner, _) => is_object(inner),
        _ => false,
    }
}

/// An optional property of a plain object is kept as two layers: whether it is
/// there, and whether it is `undefined`. Reading it sees one.
pub(crate) fn is_optional_property(stored: &Type) -> bool {
    matches!(stored, Type::Nullable(inner, _) if matches!(**inner, Type::Nullable(..)))
}

/// What reading a property gives.
pub(crate) fn read_type(stored: &Type) -> &Type {
    match stored {
        Type::Nullable(inner, _) if is_optional_property(stored) => inner,
        other => other,
    }
}
