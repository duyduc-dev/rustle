//! Combining what is known along different paths.

use crate::narrow::Narrowed;
use std::collections::HashSet;
use tsrs_frontend::ast::BindingId;

/// What is known when both of these are true.
pub(crate) fn both(a: &Narrowed, b: &Narrowed) -> Narrowed {
    let mut known = a.clone();
    for (id, kinds) in b {
        known
            .entry(*id)
            .and_modify(|held| held.retain(|kind| kinds.contains(kind)))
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
