//! The body of each `case`, where the subject is known to be what the case
//! names.

use crate::narrow::{self, Kind, Kinds, Narrowed};
use crate::state::Checker;
use crate::switch::Subject;
use crate::typed;
use std::collections::BTreeSet;
use tsrs_frontend::ast;

impl Checker {
    pub(crate) fn case_bodies(
        &mut self,
        subject: &Subject,
        cases: &[ast::Case],
        members_of_cases: &[Vec<String>],
        remaining: &BTreeSet<String>,
        entry: &Narrowed,
    ) -> Vec<typed::Case> {
        let variable = subject.variable;
        let narrowable = !self.assigned_by_closures.contains(&variable);
        let mut checked = Vec::new();
        for (index, (case, members)) in cases.iter().zip(members_of_cases).enumerate() {
            let mut holds: Kinds = members.iter().cloned().map(Kind::Object).collect();
            if case.is_default {
                holds.extend(remaining.iter().cloned().map(Kind::Object));
            }
            self.narrowed = entry.clone();
            if narrowable && !holds.is_empty() {
                // The case itself shows what it holds, whatever was known.
                let known: Option<Kinds> = entry
                    .get(&variable)
                    .map(|known| known.intersection(&holds).cloned().collect());
                let holds = known.filter(|known| !known.is_empty()).unwrap_or(holds);
                self.narrowed.insert(variable, holds);
            }
            let body = self.block(&case.body);
            if index + 1 < cases.len() && !narrow::jumps_away(&self.exhaustive, &case.body) {
                self.fail_with_help::<()>(
                    case.pos,
                    "this `case` runs into the next one",
                    "end it with `break`, `return` or `continue`",
                );
            }
            checked.push(typed::Case {
                members: members.clone(),
                numbers: Vec::new(),
                is_default: case.is_default,
                body,
            });
        }
        checked
    }
}
