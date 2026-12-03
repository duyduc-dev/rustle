//! `new Array(n).fill(value)` shares one value, so only plain values fit.

use super::{errors, expect_accepted};

const HEAD: &str = "interface P { id: i32; }\n";

#[test]
fn fill_takes_plain_values() {
    expect_accepted(&format!(
        "{HEAD}function f(n: number, s: string, b: boolean): number {{ \
         const a: number[] = new Array(n).fill(n); const t: string[] = Array(2).fill(s); \
         const c: boolean[] = new Array(1).fill(b); return a.length + t.length + c.length; }}"
    ));
}

#[test]
fn fill_refuses_what_would_be_shared() {
    for (body, message) in [
        (
            "const a = new Array(2).fill([]);",
            "cannot tell the element type of an empty array",
        ),
        ("const a = new Array(2).fill(p);", "`fill` cannot take `P`"),
        (
            "const a = new Array(\"x\").fill(0);",
            "expected `number`, found `string`",
        ),
    ] {
        let source = format!("{HEAD}function f(p: P): void {{ {body} }}");
        let found = errors(&source);
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert_eq!(found[0].message, message, "{body}");
    }
}
