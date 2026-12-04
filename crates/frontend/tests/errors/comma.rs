//! The comma operator is a list of statements, not a value.

use super::message;

#[test]
fn comma_is_not_a_value() {
    for (body, expected) in [
        (
            "let a = 1; const b = (a++, a);",
            "the comma operator gives no value yet: write the parts as statements",
        ),
        (
            "let a = 1; a++, a < 2;",
            "only calls and assignments can be used as statements",
        ),
        (
            "let a = 1; for (; a < 3; a++, a < 5) {}",
            "only calls and assignments can be used as statements",
        ),
    ] {
        let source = format!("function f(): void {{ {body} }}");
        assert_eq!(message(&source), expected, "body: {body}");
    }
}
