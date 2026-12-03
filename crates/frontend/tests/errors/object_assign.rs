//! `Object.assign` is only the copy of `{}`.

use super::message;

#[test]
fn assign_only_copies_into_an_empty_object() {
    for (body, expected) in [
        (
            "const a = { x: 1 }; Object.assign(a, { x: 2 });",
            "`Object.assign` is only supported with `{}` first, as in `Object.assign({}, a, b)`: \
             write `{ ...a, ...b }` or assign the fields",
        ),
        (
            "const a = Object.assign({ x: 1 }, { y: 2 });",
            "`Object.assign` is only supported with `{}` first, as in `Object.assign({}, a, b)`: \
             write `{ ...a, ...b }` or assign the fields",
        ),
        (
            "const a = Object.assign({});",
            "`Object.assign` needs the objects to copy: `Object.assign({}, a, b)`",
        ),
    ] {
        let source = format!("function f(): void {{ {body} }}");
        assert_eq!(message(&source), expected, "body: {body}");
    }
}
