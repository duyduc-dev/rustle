//! `a || b` as a value.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "interface P {{ id: i32; }}\n\
         function f(n: number, i: i32, s: string, b: boolean, v: i32 | null, p: P | null, q: P, \
         u: number | string, w: string | undefined): void {{ {body} }}"
    )
}

#[test]
fn the_sides_need_one_type() {
    for (body, message) in [
        (
            "const x = s || 1;",
            "the two sides of `||` have different types, `string` and `number`",
        ),
        (
            "const x = b || \"a\";",
            "the two sides of `||` have different types, `boolean` and `string`",
        ),
        (
            "const x = u || 1;",
            "a condition cannot be a `number | string`",
        ),
        ("const x: i32 = v || n;", "expected `i32`, found `number`"),
        ("const x: P = p || null;", "expected `P`, found `P | null`"),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
    expect_accepted(&source(
        "const a: number = n || 1; const c: i32 = v || i || 2; const d: P = p || q; const e: string = w || s || \"\"; \
         const g: P | null = p || null; const h: boolean = b || n > 1; const k: number = v || n; \
         const l: i32 = p?.id || 3; if (s || v) {}",
    ));
}
