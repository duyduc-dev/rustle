//! `static { ... }` blocks.

use super::message;

#[test]
fn static_blocks_have_limits() {
    for (class, expected) in [
        (
            "class A { static x: i32 = 1; static { this.x = 2; } }",
            "`this` cannot be used in a `static` member",
        ),
        (
            "class A<T> { static { } }",
            "a generic class cannot have `static` members yet",
        ),
        (
            "class A { static { return; } }",
            "A 'return' statement cannot be used inside a class static block.",
        ),
    ] {
        let source = format!("{class}\nfunction f(): void {{}}");
        assert_eq!(message(&source), expected, "class: {class}");
    }
}

#[test]
fn structured_clone_takes_one_value() {
    assert_eq!(
        message("function f(): void { const a = structuredClone(); }"),
        "`structuredClone` takes the value to copy: `structuredClone(value)`"
    );
}
