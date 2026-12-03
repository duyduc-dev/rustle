//! `new Array(n)` is only supported with `.fill(value)`.

use super::message;

#[test]
fn arrays_of_a_length_need_fill() {
    for (body, expected) in [
        (
            "const a = new Array(3);",
            "`new Array(n)` makes an array of holes: write `new Array(n).fill(value)`",
        ),
        (
            "const a = new Array(3).fill(0, 1);",
            "`fill` takes one value: a start and an end are not supported",
        ),
        (
            "const a = new Array(1, 2);",
            "`new Array(...)` takes the length only: write `[1, 2]` for items",
        ),
    ] {
        let source = format!("function f(): void {{ {body} }}");
        assert_eq!(message(&source), expected, "body: {body}");
    }
}
