//! `Math` and `**`.
//!
//! What Wasm computes exactly, and what Rust's math library computes well, stays
//! inside the Wasm. `random` is JavaScript's, and `pow` except for two powers
//! that have an exact shortcut.

use crate::generator::Generator;
use crate::math_helpers::{HALF_POWER, MAX, MIN, PERFORMANCE_NOW, ROUND, SIGN, SQUARE};
use crate::needs::Need;
use tsrs_checker::typed::{Expr, ExprKind, MathFn, Type};

impl Generator {
    /// `Math.name(...)` as V8 computes it, which the runtime has.
    fn v8(&mut self, call: &dyn Fn(&str) -> String, name: &str) -> String {
        self.need(Need::V8Math);
        call(&format!("__rt::v8_math::{name}"))
    }

    /// `ty` is the type of the result: `abs`, `min` and `max` also work on
    /// `i32`.
    pub(crate) fn math_text(&mut self, func: MathFn, args: &[Expr], ty: &Type) -> String {
        use MathFn::*;
        let values: Vec<String> = args.iter().map(|arg| self.whole(arg)).collect();
        let list = values.join(", ");
        let integer = *ty == Type::I32;
        // Written as `f64::sin(x)`, which needs no parentheses around `x`.
        let call = |function: &str| format!("{function}({list})");
        // `Math.max(...list)` has the list as its only argument.
        if matches!(func, Min | Max)
            && let [list_arg] = args
            && matches!(list_arg.ty, Type::Array(..))
        {
            let method = match (func, integer) {
                (Min, false) => "smallest",
                (Max, false) => "largest",
                (Min, true) => "smallest_whole",
                _ => "largest_whole",
            };
            return format!("{}.{method}()", values[0]);
        }
        if matches!(func, Pow | Power)
            && let Some(shortcut) = self.power_shortcut(&args[1])
        {
            return format!("{shortcut}({})", values[0]);
        }
        match func {
            Pi => "std::f64::consts::PI".to_string(),
            E => "std::f64::consts::E".to_string(),
            Ln2 => "std::f64::consts::LN_2".to_string(),
            Ln10 => "std::f64::consts::LN_10".to_string(),
            Log2e => "std::f64::consts::LOG2_E".to_string(),
            Log10e => "std::f64::consts::LOG10_E".to_string(),
            Sqrt2 => "std::f64::consts::SQRT_2".to_string(),
            Sqrt1Half => "std::f64::consts::FRAC_1_SQRT_2".to_string(),
            Asin => call("f64::asin"),
            Acos => call("f64::acos"),
            Atan => call("f64::atan"),
            Sinh => self.v8(&call, "sinh"),
            Cosh => self.v8(&call, "cosh"),
            Tanh => self.v8(&call, "tanh"),
            Cbrt => self.v8(&call, "cbrt"),
            Log2 => call("f64::log2"),
            Log1p => self.v8(&call, "log1p"),
            Expm1 => self.v8(&call, "expm1"),
            Hypot => self.v8(&call, "hypot"),
            // Through a single-precision number and back.
            Fround => format!("(({list}) as f32 as f64)"),
            // JavaScript turns a number into 32 bits by dropping the fraction and
            // wrapping around; `NaN` and the infinities give 0.
            Clz32 => format!(
                "((({list}).trunc().rem_euclid(4294967296.0) as u32).leading_zeros() as f64)"
            ),
            Imul => format!(
                "{{ let __to = |v: f64| v.trunc().rem_euclid(4294967296.0) as u32 as i32; \
                 __to({}).wrapping_mul(__to({})) as f64 }}",
                values[0], values[1]
            ),
            Floor => call("f64::floor"),
            Ceil => call("f64::ceil"),
            Trunc => call("f64::trunc"),
            Sqrt => call("f64::sqrt"),
            Exp => self.v8(&call, "exp"),
            Log => self.v8(&call, "log"),
            Log10 => self.v8(&call, "log10"),
            Sin => self.v8(&call, "sin"),
            Cos => self.v8(&call, "cos"),
            Tan => call("f64::tan"),
            Atan2 => call("f64::atan2"),
            Pow | Power => {
                self.need(Need::Js);
                call("js_sys::Math::pow")
            }
            Random => {
                self.need(Need::Js);
                call("js_sys::Math::random")
            }
            DateNow => {
                self.need(Need::Js);
                call("js_sys::Date::now")
            }
            PerformanceNow => {
                self.math_helpers.insert(PERFORMANCE_NOW);
                call("__performance_now")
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

impl Generator {
    /// The helper that computes a power exactly as JavaScript does without
    /// asking it, if this exponent has one.
    fn power_shortcut(&mut self, exponent: &Expr) -> Option<&'static str> {
        let (helper, name) = match constant(exponent)? {
            2.0 => (SQUARE, "__square"),
            0.5 => {
                self.need(Need::Js);
                (HALF_POWER, "__half_power")
            }
            _ => return None,
        };
        self.math_helpers.insert(helper);
        Some(name)
    }
}

/// The value of an expression that is a number written in the source.
fn constant(expr: &Expr) -> Option<f64> {
    match &expr.kind {
        ExprKind::Number(value) => Some(*value),
        ExprKind::Widen(inner) => match inner.kind {
            ExprKind::Integer(value) => Some(f64::from(value)),
            _ => None,
        },
        _ => None,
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
