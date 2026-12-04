//! A default value without a written type.

use super::message;

#[test]
fn only_plain_literals_give_a_type() {
    for (parameters, expected) in [
        (
            "a = [1]",
            "a parameter with a default value needs a type annotation",
        ),
        (
            "a = null",
            "a parameter with a default value needs a type annotation",
        ),
        (
            "a = 1 + 2",
            "a parameter with a default value needs a type annotation",
        ),
    ] {
        let source = format!("function f({parameters}): void {{}}");
        assert_eq!(message(&source), expected, "parameters: {parameters}");
    }
}
