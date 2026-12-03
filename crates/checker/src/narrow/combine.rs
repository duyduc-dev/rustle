//! Combining what is known along different paths.

use crate::narrow::{Kind, Kinds, Narrowed};
use std::collections::HashSet;
use tsrs_frontend::ast::BindingId;

/// What is known when both of these are true.
pub(crate) fn both(a: &Narrowed, b: &Narrowed) -> Narrowed {
    let mut known = a.clone();
    for (id, kinds) in b {
        known
            .entry(*id)
            .and_modify(|held| *held = meet(held, kinds))
            .or_insert_with(|| kinds.clone());
    }
    known
}

/// What is known when one of these is true, but not which.
pub(crate) fn either(a: &Narrowed, b: &Narrowed) -> Narrowed {
    a.iter()
        .filter_map(|(id, kinds)| b.get(id).map(|other| (*id, kinds | other)))
        .collect()
}

/// Forgets what was known about these variables.
pub(crate) fn without(known: &Narrowed, forgotten: &HashSet<BindingId>) -> Narrowed {
    known
        .iter()
        .filter(|(id, _)| !forgotten.contains(id))
        .map(|(id, kinds)| (*id, kinds.clone()))
        .collect()
}

/// The kinds in both sets, where `String` includes every `Text`.
fn meet(a: &Kinds, b: &Kinds) -> Kinds {
    let allows = |set: &Kinds, kind: &Kind| {
        set.contains(kind)
            || (matches!(kind, Kind::Text(_)) && set.contains(&Kind::String))
            // A class that a value was shown to be is one kind of its interface.
            || (matches!(kind, Kind::Instance(_))
                && set.iter().any(|other| matches!(other, Kind::Object(_))))
    };
    a.iter()
        .chain(b.iter())
        .filter(|kind| allows(a, kind) && allows(b, kind))
        .cloned()
        .collect()
}
