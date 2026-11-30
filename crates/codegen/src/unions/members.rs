//! The members of a union, and what the file does with each union.

use std::collections::{BTreeMap, BTreeSet};
use tsrs_checker::typed::Type;

/// What the file needs from one of its enums.
pub(crate) struct UnionUse {
    pub(crate) members: Vec<Type>,
    /// Variants that are taken out again after a check, by member position.
    pub(crate) accessed: BTreeSet<usize>,
    /// Turned into text.
    pub(crate) text: bool,
    /// Asked for its `kind`.
    pub(crate) kind: bool,
    /// Properties read from whichever object it holds, with their types.
    pub(crate) shared: BTreeMap<String, Type>,
}

/// The members of a union type, of either sort.
pub(crate) fn members_of(ty: &Type) -> Option<Vec<Type>> {
    match ty {
        Type::Union(members) => Some(members.clone()),
        Type::Tagged(names) => Some(names.iter().cloned().map(Type::Object).collect()),
        _ => None,
    }
}
