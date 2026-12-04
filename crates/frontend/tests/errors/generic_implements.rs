//! A class that implements a generic interface.

use super::message;

#[test]
fn the_types_must_fit_the_interface() {
    for (source, expected) in [
        (
            "interface R<T> { get(): T } class A implements R { get(): i32 { return 1; } }",
            "`R` expects 1 type argument, found 0",
        ),
        (
            "interface R<T> { get(): T } class A implements R<i32, i32> { get(): i32 { return 1; } }",
            "`R` expects 1 type argument, found 2",
        ),
        (
            "interface R { get(): i32 } class A implements R<i32> { get(): i32 { return 1; } }",
            "`R` has no type parameters",
        ),
    ] {
        assert_eq!(message(source), expected, "source: {source}");
    }
}
