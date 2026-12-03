//! `x == null` and `x != null`.

use super::{expect_accepted, expect_error};

#[test]
fn loose_comparisons_with_nothing() {
    expect_accepted(
        "function f(a: string | null, b: number | undefined, c: string | null | undefined): number { \
           if (a == null || b == undefined || c != null) { return 0; } \
           return a.length + b + (null != c ? 1 : 0); }",
    );
}

#[test]
fn loose_comparisons_must_make_sense() {
    for (body, message) in [
        (
            "const s: string = \"a\"; const x = s == null;",
            "a `string` is never `null` or `undefined`",
        ),
        (
            "const x = null == undefined;",
            "comparing `null` with `undefined` is always the same",
        ),
        (
            "const x = n == undefined;",
            "a `number` is never `null` or `undefined`",
        ),
    ] {
        expect_error(body, message);
    }
}
