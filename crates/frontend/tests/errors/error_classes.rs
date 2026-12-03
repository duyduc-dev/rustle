//! Rules for a class that extends `Error`.

use super::message;

const BASE: &str = "class A extends Error { constructor(m: string) { super(m); } }\n";

#[test]
fn error_classes_have_rules() {
    for (source, expected) in [
        (
            format!("{BASE}class B extends A {{ constructor(m: string) {{ super(m); }} }}"),
            "class `B` cannot extend `A`: extending a class that extends `Error` is not supported yet",
        ),
        (
            "class A extends Error { constructor() { super(\"a\", \"b\"); } }".to_string(),
            "`super(...)` of a class that extends `Error` takes the message only",
        ),
        (
            "class A extends Error { constructor() { } }".to_string(),
            "the constructor of a subclass must start with `super(...)`",
        ),
        (
            "class A extends Error { message: number = 1; }".to_string(),
            "class `A` incorrectly extends `Error`: property `message` is `number`, not `string`",
        ),
        (
            "class A<T> extends Error {}".to_string(),
            "a generic class cannot extend yet",
        ),
        (
            "class A extends Error { constructor() { super(); super(); } }".to_string(),
            "`super(...)` can only be the first statement of a constructor",
        ),
    ] {
        assert_eq!(message(&source), expected, "source:\n{source}");
    }
}
