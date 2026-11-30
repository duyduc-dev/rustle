//! Which types can be in a union.

use crate::conversions::without_null;
use tsrs_frontend::ast::Type;

/// The types that can be combined in a union.
pub(crate) const PRIMITIVES: [Type; 4] = [Type::Number, Type::I32, Type::String, Type::Boolean];

pub(crate) const CHECK_FIRST: &str = "check what a union holds first, with `typeof`";

pub(crate) fn involves_union(ty: &Type) -> bool {
    matches!(without_null(ty), Type::Union(_) | Type::Tagged(_))
}

/// The types a value may be apart from `null`, and whether it may be `null`.
pub(crate) fn members_of(ty: &Type) -> (Vec<Type>, bool) {
    let members = match without_null(ty) {
        Type::Union(members) => members.clone(),
        Type::Tagged(names) => names.iter().cloned().map(Type::Object).collect(),
        single => vec![single.clone()],
    };
    (members, matches!(ty, Type::Nullable(_)))
}
