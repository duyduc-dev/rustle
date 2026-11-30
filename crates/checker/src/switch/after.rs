//! What is known after a `switch`.

use crate::narrow::{self, Kind, Kinds, Narrowed};
use crate::state::Checker;
use crate::statements::has_break;
use crate::switch::Subject;
use std::collections::{BTreeSet, HashSet};
use tsrs_frontend::ast;

impl Checker {
    /// Notes whether a case always matches, which `return` checking needs.
    pub(crate) fn record_exhaustive(
        &mut self,
        id: usize,
        exhaustive: bool,
        remaining: &BTreeSet<String>,
    ) {
        if exhaustive {
            self.exhaustive.insert(id);
            return;
        }
        let tags = remaining
            .iter()
            .filter_map(|member| self.tag_of(member))
            .map(|tag| format!("\"{tag}\""))
            .collect();
        self.unmatched.insert(id, tags);
    }

    /// What follows is reached when a case ends normally or none matched.
    pub(crate) fn narrow_after_switch(
        &mut self,
        subject: &Subject,
        cases: &[ast::Case],
        remaining: BTreeSet<String>,
        exhaustive: bool,
        entry: &Narrowed,
    ) {
        let variable = subject.variable;
        let narrowable = !self.assigned_by_closures.contains(&variable);
        let mut assigned = HashSet::new();
        for case in cases {
            narrow::assigned(&case.body, &mut assigned);
        }
        self.narrowed = narrow::without(entry, &assigned);
        let only_unmatched = cases
            .iter()
            .all(|case| narrow::jumps_away(&self.exhaustive, &case.body) && !has_break(&case.body));
        if only_unmatched && !exhaustive && narrowable && !assigned.contains(&variable) {
            let rest: Kinds = remaining.into_iter().map(Kind::Object).collect();
            let known = Narrowed::from([(variable, rest)]);
            self.narrowed = narrow::both(&self.narrowed, &known);
        }
    }
}
