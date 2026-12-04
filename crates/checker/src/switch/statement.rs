//! The whole `switch`.

use crate::state::Checker;
use crate::typed;
use std::collections::BTreeSet;
use tsrs_frontend::ast::{self, Pos};

impl Checker {
    pub(crate) fn switch(
        &mut self,
        pos: Pos,
        id: usize,
        subject: &ast::Expr,
        field: &str,
        cases: &[ast::Case],
    ) -> Option<typed::StmtKind> {
        let subject = self.switch_subject(pos, subject, field)?;
        let members = self.case_members(&subject, cases);
        let listed: BTreeSet<String> = members.iter().flatten().cloned().collect();
        let remaining: BTreeSet<String> = subject.possible.difference(&listed).cloned().collect();
        let has_default = cases.iter().any(|case| case.is_default);
        let exhaustive = has_default || remaining.is_empty();

        let entry = self.narrowed.clone();
        let checked = self.case_bodies(&subject, cases, &members, &remaining, &entry);
        self.record_exhaustive(id, exhaustive, &remaining);
        self.narrow_after_switch(&subject, cases, remaining, exhaustive, &entry);
        Some(typed::StmtKind::Switch {
            subject: typed::Expr {
                ty: subject.declared,
                kind: self.variable_kind(subject.variable, subject.name),
            },
            cases: checked,
            exhaustive,
        })
    }
}
