//! `JSON.stringify`.

use super::{expect_accepted, expect_error};

#[test]
fn what_cannot_be_stringified() {
    for (body, message) in [
        (
            "const u: number | undefined = undefined; const s: string = JSON.stringify(u);",
            "`JSON.stringify` of a value that may be `undefined` gives `undefined`, not text",
        ),
        (
            "const f = (): number => 1; const s: string = JSON.stringify(f);",
            "a function cannot be turned into JSON",
        ),
        (
            "const e = new Error(\"x\"); const s: string = JSON.stringify(e);",
            "a `Error` cannot be printed yet",
        ),
        (
            "const s: number = JSON.stringify(n);",
            "expected `number`, found `string`",
        ),
        (
            "const s: string = JSON.stringify(n, null, \"  \");",
            "expected `number`, found `string`",
        ),
    ] {
        expect_error(body, message);
    }
}

#[test]
fn stringify_is_accepted() {
    expect_accepted(
        "interface P { x: number; } function f(p: P, n: number, i: i32): string { \
         JSON.stringify(p); return JSON.stringify(p) + JSON.stringify([n], null, i); }",
    );
}
