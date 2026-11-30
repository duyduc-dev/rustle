//! `switch` on a string. Rust cannot match a `Str` against literals, so the
//! `match` is on the position of the string among the texts of the cases.

use crate::generator::Generator;
use tsrs_checker::typed::{Case, Expr};

/// A Rust list of string literals, such as `&["off", "on"]`.
pub(crate) fn rust_texts<'a>(texts: impl Iterator<Item = &'a String>) -> String {
    // The debug format is a valid Rust string literal, escapes included.
    let texts: Vec<String> = texts.map(|text| format!("{text:?}")).collect();
    format!("&[{}]", texts.join(", "))
}

impl Generator {
    pub(crate) fn text_switch(&mut self, subject: &Expr, cases: &[Case], exhaustive: bool) {
        let (bodies, label) = self.open_switch(cases);
        // The texts that have an arm of their own. Those listed with `default`
        // go where every other string goes.
        let texts: Vec<&String> = cases
            .iter()
            .filter(|case| !case.is_default)
            .flat_map(|case| &case.members)
            .collect();
        let value = self.borrowed(subject);
        let list = rust_texts(texts.iter().copied());
        self.line(&format!("match {value}.which({list}) {{"));
        self.depth += 1;
        let mut next = 0;
        let mut has_rest = false;
        for (case, body) in cases.iter().zip(&bodies) {
            let pattern = if case.is_default {
                has_rest = true;
                "_".to_string()
            } else {
                let numbers: Vec<String> = (next..next + case.members.len())
                    .map(|number| number.to_string())
                    .collect();
                next += case.members.len();
                numbers.join(" | ")
            };
            self.line(&format!("{pattern} => {{"));
            self.block(body);
            self.line("}");
        }
        if !has_rest {
            // When exhaustive, the checker has proved that a case matches.
            self.line(if exhaustive {
                "_ => unreachable!(),"
            } else {
                "_ => {}"
            });
        }
        self.depth -= 1;
        self.line("}");
        self.close_switch(label);
    }
}
