//! `[a, b] = ...`, which assigns items to places.

use super::expect_body_error;

#[test]
fn array_assignment_has_rules() {
    for (body, message) in [
        (
            "let a = 1; let b = [2]; [a, ...b] = [1, 2];",
            "`...` is not supported in an assignment pattern",
        ),
        (
            "let a = 1; [a = 5] = [1];",
            "default values are not supported in an assignment pattern",
        ),
        (
            "let a = 1; let b = 2; [[a], b] = [[1], 2];",
            "nested patterns are not supported in a destructuring",
        ),
        (
            "const a = 1; let b = 2; [a, b] = [1, 2];",
            "cannot assign to `a` because it is a constant",
        ),
    ] {
        expect_body_error(body, message);
    }
}
