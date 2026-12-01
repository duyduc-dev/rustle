//! `T | undefined`, optional properties and parameters.

use crate::{errors, expect_accepted};

fn source(body: &str) -> String {
    format!(
        "interface P {{ x?: i32; y: i32 | null; }} class C {{ x?: i32; }} function g(a?: i32): void {{}} \
         function f(p: P, u: i32 | undefined, n: i32 | null, v: i32, c: C): void {{ {body} }}"
    )
}

#[track_caller]
fn expect_one(body: &str, message: &str) {
    let found: Vec<String> = errors(&source(body))
        .into_iter()
        .map(|e| e.message)
        .collect();
    assert_eq!(found, [message], "{body}");
}

#[test]
fn null_and_undefined_are_kept_apart() {
    expect_one("if (u === null) {}", "a `i32 | undefined` is never `null`");
    expect_one(
        "if (n === undefined) {}",
        "a `i32 | null` is never `undefined`",
    );
    expect_one("if (v === undefined) {}", "a `i32` is never `undefined`");
    expect_one(
        "if (u === n) {}",
        "cannot compare `i32 | undefined` with `i32 | null`",
    );
    expect_one("u = null;", "`i32 | undefined` cannot be `null`");
    expect_one("n = undefined;", "`i32 | null` cannot be `undefined`");
    expect_one("v = undefined;", "`i32` cannot be `undefined`");
    expect_one("u = n;", "expected `i32 | undefined`, found `i32 | null`");
    expect_one(
        "p.y = p.x;",
        "expected `i32 | null`, found `i32 | undefined`",
    );
    expect_one(
        "const a: i32 = u;",
        "expected `i32`, found `i32 | undefined`",
    );
    expect_one("g(n);", "expected `i32 | undefined`, found `i32 | null`");
    expect_one(
        "const q: P = { y: undefined };",
        "`i32 | null` cannot be `undefined`",
    );
    expect_one("const q: P = { x: 1 };", "this `P` is missing `y`");
    expect_one(
        "const a: i32 = p.x + 1;",
        "operator `+` needs numbers, found `i32 | undefined` and `i32`",
    );
    expect_one(
        "const s: string = `${p.x}`;",
        "cannot turn `i32 | undefined` into text",
    );
    // Each side of `? :` must fit by itself.
    assert_eq!(
        errors(&source("const a: string = v > 0 ? p.x : p.y;")).len(),
        2
    );
    assert_eq!(errors(&source("const a: i32[] = [p.x];")).len(), 1);
}

#[test]
fn checks_narrow_undefined() {
    expect_accepted(&source(
        "if (u !== undefined) { const a: i32 = u; } if (undefined === u) { return; } const b: i32 = u; \
         const x: i32 | undefined = p.x; if (x === undefined) { return; } const d: i32 = x; \
         const e: i32 = p.x ?? 0; p.x = undefined; p.x = v; p.x ??= 2; c.x = p.x; g(); g(u); g(v); g(undefined); \
         const q: P = { y: null }; const r: P = { x: undefined, y: 1 }; const s: P = { x: 1, ...q }; \
         const t: i32 | undefined = v > 0 ? v : undefined; const w: i32 | null = p.x ?? null; \
         if (p.x === v || typeof u === \"number\" || p.x === undefined) {}",
    ));
}
