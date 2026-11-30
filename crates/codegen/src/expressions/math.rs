//! `Math` and `**`.
//!
//! What Wasm computes exactly, and what Rust's math library computes well, stays
//! inside the Wasm. `pow` and `random` are JavaScript's.

use crate::generator::Generator;
use crate::math_helpers::{MAX, MIN, ROUND, SIGN};
use tsrs_checker::typed::{Expr, MathFn, Type};

impl Generator {
    /// `ty` is the type of the result: `abs`, `min` and `max` also work on
    /// `i32`.
    pub(crate) fn math_text(&mut self, func: MathFn, args: &[Expr], ty: &Type) -> String {
        use MathFn::*;
        let values: Vec<String> = args.iter().map(|arg| self.whole(arg)).collect();
        let list = values.join(", ");
        let integer = *ty == Type::I32;
        // Written as `f64::sin(x)`, which needs no parentheses around `x`.
        let call = |function: &str| format!("{function}({list})");
        match func {
            Pi => "std::f64::consts::PI".to_string(),
            E => "std::f64::consts::E".to_string(),
            Floor => call("f64::floor"),
            Ceil => call("f64::ceil"),
            Trunc => call("f64::trunc"),
            Sqrt => call("f64::sqrt"),
            Exp => call("f64::exp"),
            Log => call("f64::ln"),
            Log10 => call("f64::log10"),
            Sin => call("f64::sin"),
            Cos => call("f64::cos"),
            Tan => call("f64::tan"),
            Atan2 => call("f64::atan2"),
            Pow | Power => {
                self.uses_js = true;
                call("js_sys::Math::pow")
            }
            Random => {
                self.uses_js = true;
                call("js_sys::Math::random")
            }
            Round => {
                self.math_helpers.insert(ROUND);
                call("__round")
            }
            Sign => {
                self.math_helpers.insert(SIGN);
                call("__sign")
            }
            // `expect` stops the program, naming this line.
            Abs if integer => format!(
                "i32::checked_abs({list}).expect(\"Math.abs: the result does not fit in an i32\")"
            ),
            Abs => call("f64::abs"),
            Min if integer => pairs("i32::min", "i32::from", values),
            Max if integer => pairs("i32::max", "i32::from", values),
            Min => {
                self.math_helpers.insert(MIN);
                pairs("__min", "f64::from", values)
            }
            Max => {
                self.math_helpers.insert(MAX);
                pairs("__max", "f64::from", values)
            }
        }
    }
}

/// `f(f(a, b), c)`. A single value is passed through `alone`, which changes
/// nothing but keeps the text one unit.
fn pairs(f: &str, alone: &str, values: Vec<String>) -> String {
    let mut values = values.into_iter();
    let first = values.next().expect("the checker requires a value");
    let mut text = None;
    for value in values {
        let left = text.unwrap_or_else(|| first.clone());
        text = Some(format!("{f}({left}, {value})"));
    }
    text.unwrap_or_else(|| format!("{alone}({first})"))
}
