//! A tuple spread into a call.

use super::errors;
use super::expect_accepted;

#[test]
fn a_tuple_fills_the_parameters() {
    expect_accepted(
        "function add(a: i32, b: i32): i32 { return a + b; }\n\
         function f(p: [i32, i32]): i32 { return add(...p); }",
    );
    for (call, expected) in [
        ("add(...p, 1)", "`add` expects 2 arguments, found 3"),
        (
            "add(...pair())",
            "a tuple spread into a call must be a variable",
        ),
        ("add(...a)", "`...` can only be used in an array"),
    ] {
        let source = format!(
            "function add(a: i32, b: i32): i32 {{ return a + b; }}\n\
             function pair(): [i32, i32] {{ return [1, 2]; }}\n\
             function f(p: [i32, i32], a: i32[]): void {{ {call}; }}"
        );
        let found = errors(&source);
        assert!(!found.is_empty(), "{call}");
        assert!(
            found.iter().any(|e| e.message.contains(expected)),
            "{call}: {found:?}"
        );
    }
}
