//! `switch` on the `kind` of a union, written as `match`, and what any `switch`
//! needs around it.

use crate::generator::Generator;
use crate::generator::LoopLabels;
use crate::names::rust_name;
use crate::statements::Jump;
use crate::statements::contains_jump;
use crate::unions::members_of;
use tsrs_checker::typed::{Case, Expr, Stmt, StmtKind, Type};

/// The statements without a `break` that comes last.
pub(crate) fn without_final_break(body: &[Stmt]) -> Vec<Stmt> {
    let mut body = body.to_vec();
    match body.last_mut().map(|statement| &mut statement.kind) {
        Some(StmtKind::Break) => {
            body.pop();
        }
        Some(StmtKind::Block(inner)) => *inner = without_final_break(inner),
        _ => {}
    }
    body
}

impl Generator {
    pub(crate) fn switch(&mut self, subject: &Expr, cases: &[Case], exhaustive: bool) {
        if subject.ty.is_string() {
            return self.text_switch(subject, cases, exhaustive);
        }
        if matches!(subject.ty, Type::Number | Type::I32) {
            return self.number_switch(subject, cases, exhaustive);
        }
        let (inner, nullable) = match &subject.ty {
            Type::Nullable(inner, _) => (&**inner, true),
            other => (other, false),
        };
        let members = members_of(inner).expect("the checker switches on unions");
        let name = self.union_type(&members);

        let (bodies, label) = self.open_switch(cases);

        let pattern = |member: &str| {
            let variant = format!("{name}::{}(_)", rust_name(member));
            if nullable {
                format!("Some({variant})")
            } else {
                variant
            }
        };
        let names: Vec<&String> = members
            .iter()
            .filter_map(|member| match member {
                Type::Object(name) => Some(name),
                _ => None,
            })
            .collect();
        // Named by a case other than `default`.
        let named: Vec<&String> = cases
            .iter()
            .filter(|case| !case.is_default)
            .flat_map(|case| &case.members)
            .collect();

        // Matching a variable itself does not move or borrow it, so an arm may
        // assign to it.
        let value = self.borrowed(subject);
        self.line(&format!("match {value} {{"));
        self.depth += 1;
        let mut has_rest = false;
        for (case, body) in cases.iter().zip(&bodies) {
            let patterns: Vec<String> = if case.is_default {
                // `None` cannot happen, but must be covered too.
                let reachable = nullable || names.iter().any(|member| !named.contains(member));
                if !reachable {
                    continue;
                }
                has_rest = true;
                vec!["_".to_string()]
            } else {
                case.members.iter().map(|member| pattern(member)).collect()
            };
            self.line(&format!("{} => {{", patterns.join(" | ")));
            self.block(body);
            self.line("}");
        }
        let all_listed = names
            .iter()
            .all(|member| cases.iter().any(|case| case.members.contains(member)));
        if !has_rest && (nullable || !all_listed) {
            if exhaustive {
                // The checker has proved that one of the cases matches.
                self.line("_ => unreachable!(),");
            } else {
                self.line("_ => {}");
            }
        }
        self.depth -= 1;
        self.line("}");

        self.close_switch(label);
    }

    /// Gets ready for the arms of a `match`: their statements, without a final
    /// `break`, and the label that any other `break` leaves, if there is one.
    pub(crate) fn open_switch(&mut self, cases: &[Case]) -> (Vec<Vec<Stmt>>, Option<String>) {
        // A `break` at the end of a case is what an arm does anyway. Any other
        // leaves a labeled block around the `match`.
        let bodies: Vec<Vec<Stmt>> = cases
            .iter()
            .map(|case| without_final_break(&case.body))
            .collect();
        let label = bodies
            .iter()
            .any(|body| contains_jump(body, Jump::Break))
            .then(|| {
                self.loop_count += 1;
                format!("'switch{}", self.loop_count)
            });
        if let Some(label) = &label {
            self.line(&format!("{label}: {{"));
            self.depth += 1;
        }
        // `continue` still means the surrounding loop.
        let on_continue = self.loops.last().and_then(|l| l.on_continue.clone());
        self.loops.push(LoopLabels {
            on_break: label.clone(),
            on_continue,
        });
        (bodies, label)
    }

    pub(crate) fn close_switch(&mut self, label: Option<String>) {
        self.loops.pop();
        if label.is_some() {
            self.depth -= 1;
            self.line("}");
        }
    }
}
