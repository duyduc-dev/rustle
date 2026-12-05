//! `switch` on a number.

use crate::narrow;
use crate::state::Checker;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, Label, Pos, Type};

impl Checker {
    /// Only a `default` makes some case always match: no list of numbers covers
    /// them all.
    pub(crate) fn number_switch(
        &mut self,
        id: usize,
        subject: typed::Expr,
        name: &str,
        cases: &[ast::Case],
        // The numbers of the enum switched on, if it is one.
        members: Option<Vec<f64>>,
    ) -> Option<typed::StmtKind> {
        let numbers = self.case_numbers(name, &subject.ty, cases);
        let covered =
            members.is_some_and(|all| all.iter().all(|m| numbers.iter().flatten().any(|n| n == m)));
        let exhaustive = covered || cases.iter().any(|case| case.is_default);
        if exhaustive {
            self.exhaustive.insert(id);
        }
        let entry = self.narrowed.clone();
        let mut assigned = HashSet::new();
        let mut checked = Vec::new();
        for (index, (case, numbers)) in cases.iter().zip(numbers).enumerate() {
            let body = self.flat_case(cases, index, &entry, None);
            narrow::assigned(&case.body, &mut assigned);
            checked.push(typed::Case {
                members: Vec::new(),
                numbers,
                is_default: case.is_default,
                body,
            });
        }
        self.narrowed = narrow::without(&entry, &assigned);
        Some(typed::StmtKind::Switch {
            subject,
            cases: checked,
            exhaustive,
        })
    }

    /// The numbers each case names. Wrong ones are reported and left out.
    fn case_numbers(&mut self, name: &str, subject: &Type, cases: &[ast::Case]) -> Vec<Vec<f64>> {
        let mut seen: Vec<f64> = Vec::new();
        let mut listed = Vec::new();
        for case in cases {
            let mut own = Vec::new();
            for (label, pos) in &case.tags {
                match self.case_number(*pos, name, subject, label) {
                    // `==` also finds `-0` to be `0`, as `===` does in JS.
                    Some(number) if seen.contains(&number) => {
                        let message = format!("{number} has a `case` already");
                        self.fail::<()>(*pos, message);
                    }
                    Some(number) => {
                        seen.push(number);
                        own.push(number);
                    }
                    None => {}
                }
            }
            listed.push(own);
        }
        listed
    }

    fn case_number(&mut self, pos: Pos, name: &str, subject: &Type, label: &Label) -> Option<f64> {
        let Label::Number(number) = *label else {
            return self.fail(pos, format!("`{name}` is a number: this `case` is not"));
        };
        let fits = number.fract() == 0.0 && number.abs() <= f64::from(i32::MAX);
        let lowest = number == f64::from(i32::MIN);
        if *subject == Type::I32 && !(fits || lowest) {
            let message = format!("`{name}` is an `i32`, so it is never {number}");
            return self.fail(pos, message);
        }
        Some(number)
    }
}
