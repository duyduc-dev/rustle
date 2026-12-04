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
    // As text, an empty value is "undefined", as in JS.
    expect_one(
        "const s: number = `${p.x}`;",
        "expected `number`, found `string`",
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

fn lookups(body: &str) -> String {
    format!(
        "interface I {{ id: i32; tag: string | null; }} \
         function f(a: i32[], b: (i32 | null)[], m: Map<string, i32>, w: Map<string, i32 | null>, \
         i: I | undefined, s: string, n: i32 | null): void {{ {body} }}"
    )
}

#[test]
fn lookups_give_undefined_where_they_stand() {
    expect_accepted(&lookups(
        "const x: i32 | undefined = a.at(0); const y: i32 | undefined = m.get(s); \
         const z: i32 | undefined = a.find((v: i32): boolean => true); const c: string | undefined = s.at(0); \
         const d: i32 | undefined = i?.id; console.log(a.at(0), m.get(s), i?.id); \
         if (m.get(s) === undefined || a.at(1) === 2 || i?.id === m.get(s)) {}",
    ));
}

#[test]
fn null_or_undefined_needs_a_fallback() {
    let either = "this may be `null` or `undefined`, which tsrs cannot tell apart";
    for body in [
        "const x: i32 | null = b.at(0);",
        "const x: i32 | null = b.find((v: i32 | null): boolean => true);",
        "const x: i32 | null = w.get(s);",
        "const x: string | null = i?.tag;",
        "console.log(w.get(s));",
        "if (w.get(s) === null) {}",
        "if (i?.tag === undefined) {}",
        "const x: i32 | null = s === \"\" ? w.get(s) : null;",
        "const x: i32 | null = n ?? w.get(s);",
    ] {
        let found: Vec<String> = errors(&lookups(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [either], "{body}");
    }
    let other = "one side may be `null` or `undefined`, so the other must be neither";
    for body in ["if (w.get(s) === n) {}", "if (w.get(s) !== w.get(s)) {}"] {
        let found: Vec<String> = errors(&lookups(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [other], "{body}");
    }
    expect_accepted(&lookups(
        "const x: i32 | null = w.get(s) ?? null; const y: i32 = b.at(0) ?? 0; \
         const z: string = i?.tag ?? \"-\"; if (w.get(s) === 1 || i?.tag !== \"x\") {}",
    ));
}

#[test]
fn an_element_may_be_undefined_where_that_is_expected() {
    for source in [
        "function f(a: i32[], i: i32): i32 | undefined { return a[i]; }",
        "function f(a: string[], i: i32): void { const x: string | undefined = a[i]; }",
        "function f(a: i32[], i: i32): void { let x: i32 | undefined = undefined; x = a[i]; }",
    ] {
        expect_accepted(source);
    }
    // Where `undefined` is not expected, the element must be there.
    expect_accepted("function f(a: i32[], i: i32): i32 { return a[i]; }");
}

fn both_source(body: &str) -> String {
    format!(
        "function f(b: i32 | null | undefined, u: i32 | undefined, n: i32 | null, v: i32): void {{ {body} }}"
    )
}

#[test]
fn a_type_with_both_nothings_is_accepted() {
    for body in [
        "const a: i32 | null | undefined = null; const c: i32 | null | undefined = undefined; const d: i32 | null | undefined = 5;",
        "const x: i32 = b ?? 0;",
        "if (b === null) {} if (b === undefined) {} if (b !== null) {} if (b !== undefined) {}",
        "if (b !== null && b !== undefined) { const x: i32 = b; }",
        "if (b === null) { const x: i32 | null = b; }",
        "if (b === undefined) { const x: i32 | undefined = b; }",
        "if (b !== null) { const x: i32 | undefined = b; }",
        "if (b !== undefined) { const x: i32 | null = b; }",
        "const x: i32 = b!;",
        "const y: i32 | null | undefined = u; const z: i32 | null | undefined = n;",
        "const y: i32 | null | undefined = v;",
    ] {
        expect_accepted(&both_source(body));
    }
}

#[test]
fn both_nothings_are_not_one() {
    let source = |body: &str| both_source(body);
    let found = |body: &str| -> Vec<String> {
        errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect()
    };
    assert_eq!(
        found("u = b;"),
        ["expected `i32 | undefined`, found `i32 | null | undefined`"]
    );
    assert_eq!(
        found("n = b;"),
        ["expected `i32 | null`, found `i32 | null | undefined`"]
    );
    assert_eq!(
        found("v = b;"),
        ["expected `i32`, found `i32 | null | undefined`"]
    );
    assert_eq!(
        found("if (b === undefined) { n = b; }"),
        ["expected `i32 | null`, found `i32 | undefined`"]
    );
}

#[test]
fn optional_with_null_is_all_three() {
    expect_accepted(
        "interface U { name: string; nick?: string | null; } \
         function f(u: U, a?: string | null): string { \
           const n: string | null | undefined = u.nick; \
           u.nick = null; u.nick = undefined; u.nick = \"x\"; \
           return (u.nick ?? a ?? \"none\") + (n === null ? \"\" : \"\"); }",
    );
}
