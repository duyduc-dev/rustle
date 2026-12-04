//! Which members of the union each `case` is for.

use crate::state::Checker;
use crate::switch::Subject;
use std::collections::BTreeSet;
use tsrs_frontend::ast::{self, Label};

impl Checker {
    /// For each case, the members its labels name. Wrong labels are reported
    /// and left out.
    pub(crate) fn case_members(
        &mut self,
        subject: &Subject,
        cases: &[ast::Case],
    ) -> Vec<Vec<String>> {
        let name = subject.name;
        let field = &subject.field;
        let mut listed = BTreeSet::new();
        let mut members_of_cases = Vec::new();
        for case in cases {
            let mut members = Vec::new();
            for (label, tag_pos) in &case.tags {
                let tag = match label {
                    Label::Text(tag) => tag,
                    Label::Number(number) => {
                        let message = format!("`{name}.{field}` is never {number}");
                        self.fail::<()>(*tag_pos, message);
                        continue;
                    }
                };
                let Some(member) = self.member_with_tag(&subject.all, tag) else {
                    self.fail::<()>(*tag_pos, format!("`{name}.{field}` is never \"{tag}\""));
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
        members_of_cases
    }
}
