//! `switch` on a string, and what it shares with one on a number.

use crate::narrow;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use std::collections::{BTreeSet, HashSet};
use tsrs_frontend::ast::{self, ExprKind, Label, Pos, Type};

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
        let ExprKind::Variable { id: variable, name } = &subject.kind else {
            return self.fail(pos, "`switch` is only supported on a variable");
        };
        let value = self.read(*variable, name);
        // The numbers of an enum that has them: a switch naming all is exhaustive.
        let members = match &value.ty {
            Type::Enum(of) => {
                self.enums
                    .get(of)
                    .filter(|declared| !declared.text)
                    .map(|declared| {
                        declared
                            .members
                            .iter()
                            .filter_map(|member| match member.value {
                                tsrs_frontend::ast::EnumValue::Number(n) => Some(f64::from(n)),
                                _ => None,
                            })
                            .collect::<Vec<f64>>()
                    })
            }
            _ => None,
        };
        // An enum is switched on as its numbers, or as the texts it has.
        let value = match &value.ty {
            Type::Enum(of) => match self.enums.get(of) {
                Some(declared) if declared.text => {
                    let texts = declared
                        .members
                        .iter()
                        .filter_map(|member| match &member.value {
                            tsrs_frontend::ast::EnumValue::Text(text) => Some(text.clone()),
                            _ => None,
                        })
                        .collect();
                    typed::Expr {
                        ty: Type::Text(texts),
                        kind: value.kind,
                    }
                }
                _ => self.enum_as_value(value),
            },
            _ => value,
        };
        if matches!(value.ty, Type::Number | Type::I32) {
            return self.number_switch(id, value, name, cases, members);
        }
        let texts = self.text_subject(pos, subject, name, &value.ty)?;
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
            cases: self.text_case_bodies(cases, listed, *variable),
            subject: value,
            exhaustive,
        })
    }

    /// The texts a subject that is no number can be.
    fn text_subject(
        &mut self,
        pos: Pos,
        subject: &ast::Expr,
        name: &str,
        ty: &Type,
    ) -> Option<Texts> {
        match ty {
            Type::Text(texts) => Some(Some(texts.iter().cloned().collect())),
            Type::String => Some(None),
            Type::Nullable(..) => self.may_be_null(subject, ty),
            Type::Tagged(_) => {
                let field = self.union_field(match ty {
                    Type::Tagged(members) => members,
                    _ => unreachable!(),
                });
                let message = format!("to `switch` on a union, write `switch ({name}.{field})`");
                self.fail(pos, message)
            }
            other => {
                let found = type_name(other);
                let message = format!("`switch` needs a string or a number, found `{found}`");
                self.fail(pos, message)
            }
        }
    }

    /// The texts each case names. Wrong ones are reported and left out.
    fn case_texts(&mut self, name: &str, texts: &Texts, cases: &[ast::Case]) -> Vec<Vec<String>> {
        let mut seen = HashSet::new();
        let mut listed = Vec::new();
        for case in cases {
            let mut own = Vec::new();
            for (label, pos) in &case.tags {
                let Label::Text(text) = label else {
                    let message = format!("`{name}` is a string: this `case` is not");
                    self.fail::<()>(*pos, message);
                    continue;
                };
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
        subject: ast::BindingId,
    ) -> Vec<typed::Case> {
        let entry = self.narrowed.clone();
        let mut assigned = HashSet::new();
        let mut checked = Vec::new();
        for (index, (case, members)) in cases.iter().zip(listed).enumerate() {
            // In a case that names texts, a `string` is one of them.
            let known = if case.is_default || members.is_empty() {
                None
            } else {
                self.text_known(subject, &members)
            };
            let body = self.flat_case(cases, index, &entry, known);
            narrow::assigned(&case.body, &mut assigned);
            checked.push(typed::Case {
                members,
                numbers: Vec::new(),
                is_default: case.is_default,
                body,
            });
        }
        self.narrowed = narrow::without(&entry, &assigned);
        checked
    }

    /// The body of a case that says nothing about its subject. It starts from
    /// what was known before the `switch`, and must not run into the next one.
    pub(crate) fn flat_case(
        &mut self,
        cases: &[ast::Case],
        index: usize,
        entry: &narrow::Narrowed,
        known: Option<(ast::BindingId, narrow::Kinds)>,
    ) -> Vec<typed::Stmt> {
        let case = &cases[index];
        self.narrowed = entry.clone();
        if let Some((id, kinds)) = known {
            self.narrowed.insert(id, kinds);
        }
        let body = self.block(&case.body);
        if index + 1 < cases.len() && !narrow::jumps_away(&self.exhaustive, &case.body) {
            self.fail_with_help::<()>(
                case.pos,
                "this `case` runs into the next one",
                "end it with `break`, `return` or `continue`",
            );
        }
        body
    }
}
