//! A type of number literals is a number.

use super::expect_accepted;

#[test]
fn number_literal_types_are_numbers() {
    expect_accepted(
        "type D = 1 | 2 | -1;\n\
         function f(d: D, e: 3): number { const x: D = 2; return d + e + x; }",
    );
}
