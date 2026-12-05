//! `switch` on a number, written as `match`.

use crate::generator::Generator;
use tsrs_checker::typed::{Case, Expr, Type};

impl Generator {
    pub(crate) fn number_switch(&mut self, subject: &Expr, cases: &[Case], exhaustive: bool) {
        let (bodies, label) = self.open_switch(cases);
        let value = self.borrowed(subject);
        self.line(&format!("match {value} {{"));
        self.depth += 1;
        let mut has_rest = false;
        for (case, body) in cases.iter().zip(&bodies) {
            // The numbers listed with `default` go where every other one goes.
            let pattern = if case.is_default {
                has_rest = true;
                "_".to_string()
            } else {
                let patterns: Vec<String> = case
                    .numbers
                    .iter()
                    .map(|&number| pattern(number, &subject.ty))
                    .collect();
                patterns.join(" | ")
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

/// A number as a pattern. A `f64` one matches as `===` does: `-0.0` is `0.0`,
/// and `NaN` matches nothing.
fn pattern(number: f64, subject: &Type) -> String {
    match subject {
        // The checker has seen that it is a whole number that fits.
        Type::I32 => format!("{}", number as i32),
        // The debug format is a valid Rust `f64` literal.
        _ => format!("{number:?}"),
    }
}
