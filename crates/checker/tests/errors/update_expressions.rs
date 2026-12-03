//! `i++` and `x = y` used as values.

use super::{expect_accepted, expect_error};

#[test]
fn updates_as_values() {
    expect_accepted(
        "class C { n: i32 = 0; take(): i32 { return this.n++; } } \
         function f(a: number[], c: C): number { \
           let i = 0; let j = 0; j = i = 2; \
           const x = a[i++] + ++i + --j + i--; return x + c.take(); }",
    );
}

#[test]
fn updates_must_make_sense() {
    for (body, message) in [
        (
            "let t = true; const x = t++;",
            "`t` is a `boolean`, so it can only be assigned with `=`",
        ),
        ("const x = (b = 5);", "expected `boolean`, found `number`"),
        (
            "let t: i32 = 0; const x: string = t++;",
            "expected `string`, found `i32`",
        ),
    ] {
        expect_error(body, message);
    }
}
