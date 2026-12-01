//! `switch` on a string.

use crate::narrow;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use std::collections::{BTreeSet, HashSet};
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

/// The texts a subject can be, or `None` for any string.
type Texts = Option<BTreeSet<String>>;

impl Checker {
    /// Some case always matches when the cases name all the texts the subject
    /// can be, or there is a `default`.
    pub(crate) fn text_switch(
        &mut self,
        pos: Pos,
        id: usize,
        subject: &ast::Expr,
        cases: &[ast::Case],
    ) -> Option<typed::StmtKind> {
        let (name, value, texts) = self.text_subject(pos, subject)?;
        let listed = self.case_texts(name, &texts, cases);
        let remaining: Texts = texts.map(|mut texts| {
            for text in listed.iter().flatten() {
                texts.remove(text);
            }
            texts
        });
        let has_default = cases.iter().any(|case| case.is_default);
        let exhaustive = has_default || remaining.as_ref().is_some_and(BTreeSet::is_empty);
        if exhaustive {
            self.exhaustive.insert(id);
        } else if let Some(remaining) = remaining {
            let quoted = remaining.iter().map(|text| format!("{text:?}")).collect();
            self.unmatched.insert(id, quoted);
        }
        Some(typed::StmtKind::Switch {
            cases: self.text_case_bodies(cases, listed),
            subject: value,
            exhaustive,
        })
    }

    fn text_subject<'a>(
        &mut self,
        pos: Pos,
        subject: &'a ast::Expr,
    ) -> Option<(&'a str, typed::Expr, Texts)> {
        let ExprKind::Variable { id, name } = &subject.kind else {
            return self.fail(pos, "`switch` is only supported on a variable");
        };
        let value = self.read(*id, name);
        let texts = match &value.ty {
            Type::Text(texts) => Some(texts.iter().cloned().collect()),
            Type::String => None,
            Type::Nullable(..) => return self.may_be_null(subject, &value.ty),
            Type::Tagged(_) => {
                let message = format!("to `switch` on a union, write `switch ({name}.kind)`");
                return self.fail(pos, message);
            }
            other => {
                let found = type_name(other);
                return self.fail(pos, format!("`switch` needs a string, found `{found}`"));
            }
        };
        Some((name, value, texts))
    }

    /// The texts each case names. Wrong ones are reported and left out.
    fn case_texts(&mut self, name: &str, texts: &Texts, cases: &[ast::Case]) -> Vec<Vec<String>> {
        let mut seen = HashSet::new();
        let mut listed = Vec::new();
        for case in cases {
            let mut own = Vec::new();
            for (text, pos) in &case.tags {
                if texts.as_ref().is_some_and(|texts| !texts.contains(text)) {
                    self.fail::<()>(*pos, format!("`{name}` is never \"{text}\""));
                } else if !seen.insert(text.clone()) {
                    self.fail::<()>(*pos, format!("\"{text}\" has a `case` already"));
                } else {
                    own.push(text.clone());
                }
            }
            listed.push(own);
        }
        listed
    }

    /// Each body starts from what was known before the `switch`. Afterwards,
    /// nothing is known about what any of them assigned.
    fn text_case_bodies(
        &mut self,
        cases: &[ast::Case],
        listed: Vec<Vec<String>>,
    ) -> Vec<typed::Case> {
        let entry = self.narrowed.clone();
        let mut assigned = HashSet::new();
        let mut checked = Vec::new();
        for (index, (case, members)) in cases.iter().zip(listed).enumerate() {
            self.narrowed = entry.clone();
            let body = self.block(&case.body);
            narrow::assigned(&case.body, &mut assigned);
            if index + 1 < cases.len() && !narrow::jumps_away(&self.exhaustive, &case.body) {
                self.fail_with_help::<()>(
                    case.pos,
                    "this `case` runs into the next one",
                    "end it with `break`, `return` or `continue`",
                );
            }
            checked.push(typed::Case {
                members,
                is_default: case.is_default,
                body,
            });
        }
        self.narrowed = narrow::without(&entry, &assigned);
        checked
    }
}
