//! Whether a `switch` returns on every path.

use crate::statements::{always_returns_in, has_break};
use std::collections::HashSet;
use tsrs_frontend::ast;

/// Does every path through this `switch` end in `return`, or never end?
pub(crate) fn switch_returns(exhaustive: &HashSet<usize>, id: usize, cases: &[ast::Case]) -> bool {
    exhaustive.contains(&id)
        && cases
            .iter()
            .all(|case| always_returns_in(exhaustive, &case.body) && !has_break(&case.body))
}
