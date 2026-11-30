//! `<` and the like between strings.

use std::cmp::Ordering;

use super::Str;

// JS compares strings code unit by code unit, which is how Rust compares the
// units of a `Str`. `PartialOrd` is what `<` uses.
impl PartialOrd for Str {
    fn partial_cmp(&self, other: &Str) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Str {
    fn cmp(&self, other: &Str) -> Ordering {
        self.units().cmp(other.units())
    }
}
