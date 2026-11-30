//! `switch` on the `kind` of a union.

use crate::narrow;
use crate::narrow::Kind;
use crate::narrow::Kinds;
use crate::state::Checker;
use crate::statements::always_returns_in;
use crate::statements::has_break;
use crate::type_name::type_name;
use crate::typed;
use std::collections::{BTreeSet, HashSet};
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

/// Does every path through this `switch` end in `return`, or never end?
pub(crate) fn switch_returns(exhaustive: &HashSet<usize>, id: usize, cases: &[ast::Case]) -> bool {
    exhaustive.contains(&id)
        && cases
            .iter()
            .all(|case| always_returns_in(exhaustive, &case.body) && !has_break(&case.body))
}

impl Checker {
    pub(crate) fn switch(
        &mut self,
        pos: Pos,
        id: usize,
        subject: &ast::Expr,
        cases: &[ast::Case],
    ) -> Option<typed::StmtKind> {
        let ExprKind::Variable { id: variable, name } = &subject.kind else {
            return self.fail(
                pos,
                "`switch` is only supported on the `kind` of a variable",
            );
        };
        let variable = *variable;
        let current = self.read(variable, name);
        if matches!(current.ty, Type::Nullable(_)) {
            return self.may_be_null(subject, &current.ty);
        }
        let declared = self.variables[&variable].clone();
        let all = match &declared {
            Type::Nullable(inner) => &**inner,
            other => other,
        };
        let Type::Tagged(all) = all else {
            let message = match &current.ty {
                Type::Object(owner) if self.tag_of(owner).is_some() => {
                    format!("`{name}` is always a `{owner}`, so there is nothing to `switch` on")
                }
                other => format!(
                    "`switch` needs a union of types with a `kind`, found `{}`",
                    type_name(other)
                ),
            };
            return self.fail(pos, message);
        };
        // What it can still be here.
        let possible: BTreeSet<String> = match &current.ty {
            Type::Tagged(members) => members.iter().cloned().collect(),
            Type::Object(member) => BTreeSet::from([member.clone()]),
            _ => all.iter().cloned().collect(),
        };

        let mut listed = BTreeSet::new();
        let mut members_of_cases = Vec::new();
        for case in cases {
            let mut members = Vec::new();
            for (tag, tag_pos) in &case.tags {
                let Some(member) = self.member_with_tag(all, tag) else {
                    self.fail::<()>(*tag_pos, format!("`{name}.kind` is never \"{tag}\""));
                    continue;
                };
                if !listed.insert(member.clone()) {
                    self.fail::<()>(*tag_pos, format!("\"{tag}\" has a `case` already"));
                    continue;
                }
                members.push(member);
            }
            members_of_cases.push(members);
        }
        let remaining: BTreeSet<String> = possible.difference(&listed).cloned().collect();
        let has_default = cases.iter().any(|case| case.is_default);
        let exhaustive = has_default || remaining.is_empty();

        let narrowable = !self.assigned_by_closures.contains(&variable);
        let mut assigned = HashSet::new();
        for case in cases {
            narrow::assigned(&case.body, &mut assigned);
        }
        let entry = self.narrowed.clone();
        let mut checked = Vec::new();
        for (index, (case, members)) in cases.iter().zip(&members_of_cases).enumerate() {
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
                is_default: case.is_default,
                body,
            });
        }
        if exhaustive {
            self.exhaustive.insert(id);
        } else {
            let tags = remaining
                .iter()
                .filter_map(|member| self.tag_of(member))
                .map(|tag| format!("\"{tag}\""))
                .collect();
            self.unmatched.insert(id, tags);
        }

        // What follows is reached when a case ends normally or none matched.
        self.narrowed = narrow::without(&entry, &assigned);
        let only_unmatched = cases
            .iter()
            .all(|case| narrow::jumps_away(&self.exhaustive, &case.body) && !has_break(&case.body));
        if only_unmatched && !exhaustive && narrowable && !assigned.contains(&variable) {
            let rest: Kinds = remaining.into_iter().map(Kind::Object).collect();
            let known = narrow::Narrowed::from([(variable, rest)]);
            self.narrowed = narrow::both(&self.narrowed, &known);
        }
        Some(typed::StmtKind::Switch {
            subject: typed::Expr {
                ty: declared,
                kind: self.variable_kind(variable, name),
            },
            cases: checked,
            exhaustive,
        })
    }
}
