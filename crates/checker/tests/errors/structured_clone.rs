//! `structuredClone`: a copy made through text.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "class Holder {{ n: i32 = 1; }}\n\
         interface P {{ x: i32; list: string[] }}\n\
         function f(p: P, h: Holder, m: Map<string, i32>, i: i32, u: string | undefined): void {{ {body} }}"
    )
}

#[test]
fn what_cannot_be_copied() {
    for (body, message) in [
        (
            "const c = structuredClone(h);",
            "a class cannot be made by `JSON.parse`: its methods would be missing",
        ),
        (
            "const c = structuredClone(m);",
            "`JSON.parse` cannot make a `Map`: JSON has no such thing",
        ),
    ] {
        let found = errors(&source(body));
        assert_eq!(found.len(), 1, "{body}");
        assert_eq!(found[0].message, message, "{body}");
    }
}

#[test]
fn what_can_be_copied() {
    expect_accepted(&source(
        "const c: P = structuredClone(p); const n: i32 = structuredClone(i); c.x = n;",
    ));
}
