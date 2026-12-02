//! `Math` functions give the same bits as V8, not only nearly the same.

use super::v8_math_cases::*;
use crate::v8_math;

fn check(name: &str, f: fn(f64) -> f64, cases: &[(u64, u64)]) {
    let mut wrong = Vec::new();
    for &(input, expected) in cases {
        let (x, want) = (f64::from_bits(input), f64::from_bits(expected));
        let got = f(x);
        // Every `NaN` is the same here.
        if !(got.is_nan() && want.is_nan()) && got.to_bits() != want.to_bits() {
            wrong.push(format!("{name}({x:e}) = {got:e}, V8 {want:e}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} differ:\n{}",
        wrong.len(),
        cases.len(),
        wrong.join("\n")
    );
}

#[test]
fn sin() {
    check("sin", v8_math::sin, SIN);
}
#[test]
fn cos() {
    check("cos", v8_math::cos, COS);
}
#[test]
fn log() {
    check("log", v8_math::log, LOG);
}
#[test]
fn log10() {
    check("log10", v8_math::log10, LOG10);
}
#[test]
fn log1p() {
    check("log1p", v8_math::log1p, LOG1P);
}
#[test]
fn sinh() {
    check("sinh", v8_math::sinh, SINH);
}
#[test]
fn cosh() {
    check("cosh", v8_math::cosh, COSH);
}
#[test]
fn tanh() {
    check("tanh", v8_math::tanh, TANH);
}
#[test]
fn cbrt() {
    check("cbrt", v8_math::cbrt, CBRT);
}
