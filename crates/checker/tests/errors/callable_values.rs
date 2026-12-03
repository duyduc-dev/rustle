//! `Number`, `String` and `Boolean` used as functions.

use super::{expect_accepted, expect_error};

#[test]
fn conversion_functions_are_values() {
    expect_accepted(
        "function f(s: string[]): number { \
           const g: (x: string) => number = Number; \
           const h: (x: number) => string = String; \
           return s.map(Number).length + s.map(Boolean).length + g(\"1\") + h(2).length + s.filter(Boolean).length; }",
    );
}

#[test]
fn a_conversion_function_needs_its_use_to_give_the_type() {
    expect_error(
        "const g = Number;",
        "cannot tell the type of `value`: nothing here says it",
    );
}

#[test]
fn unary_plus_converts_like_number() {
    expect_accepted("function f(s: string, b: boolean, n: i32): number { return +s + +b + +n; }");
    expect_error("const k = +[1];", "`Number` cannot convert `number[]`");
}
