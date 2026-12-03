//! Object types written where they are used.

use super::{expect_accepted, expect_error};

#[test]
fn inline_types_are_accepted() {
    expect_accepted(
        "interface O { c: { name: string }; l: { n: i32 }[] } \
         function f(p: { x: number; y: number }, q: { x: number; y: number } | null): number { \
           const a: { x: number; y: number } = p; const o: O = { c: { name: \"a\" }, l: [] }; \
           return a.x + (q === null ? 0 : q.y) + o.l.length; }",
    );
}

#[test]
fn inline_types_are_checked() {
    for (body, message) in [
        (
            "const p: { x: number } = {};",
            "this `{ x: number }` is missing `x`",
        ),
        (
            "const p: { x: number } = { x: 1 }; const y = p.y;",
            "property `y` does not exist on `{ x: number }`",
        ),
        (
            "const p: { x: number } = { x: 1 }; const q: { y: number } = p;",
            "expected `{ y: number }`, found `{ x: number }`",
        ),
    ] {
        expect_error(body, message);
    }
}
