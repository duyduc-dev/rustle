//! Functions compare by identity.

use super::errors;
use super::expect_accepted;

#[test]
fn a_function_in_a_variable_can_be_compared() {
    expect_accepted(
        "function f(a: () => i32, b: (() => i32) | null): boolean { return a === a && a !== b && b === null; }",
    );
    let found = errors(
        "function id(): i32 { return 1; }\n\
         function f(a: () => i32): boolean { return a === id; }",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("cannot be compared"), "{found:?}");
    let found = errors("function f(a: () => i32, b: () => string): boolean { return a === b; }");
    assert_eq!(found.len(), 1, "{found:?}");
}
