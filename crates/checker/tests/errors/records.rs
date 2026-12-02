//! `Record<string, V>`, `Object.keys` and `Object.values`.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "class Holder {{ inner: Record<string, i32> = {{}}; }}\n\
         function f(r: Record<string, i32>, m: Map<string, i32>, i: i32, t: string): void {{ {body} }}"
    )
}

#[test]
fn records_are_checked() {
    for (body, message) in [
        ("i = r[t];", "expected `i32`, found `i32 | undefined`"),
        ("r[i] = 1;", "expected `string`, found `i32`"),
        ("r[t] = t;", "expected `i32`, found `string`"),
        (
            "r[t] += 1;",
            "a missing key makes `record[key]` an `undefined`, so it cannot be changed in place",
        ),
        (
            "r.get(t);",
            "method `get` is not supported on `Record<string, i32>`",
        ),
        (
            "const x: Record<string, i32> = { a: t };",
            "expected `i32`, found `string`",
        ),
        (
            "const x: Record<string, i32> = m;",
            "expected `Record<string, i32>`, found `Map<string, i32>`",
        ),
        (
            "const k = Object.keys(m);",
            "`Object.keys` takes a `Record`, found `Map<string, i32>`",
        ),
        (
            "const k: i32[] = Object.keys(r);",
            "expected `i32[]`, found `string[]`",
        ),
        ("delete r[i];", "expected `string`, found `i32`"),
        (
            "delete m[t];",
            "`delete` takes a key of a `Record`, found `Map<string, i32>`",
        ),
        (
            "const b: boolean = t in m;",
            "the `in` operator takes a `Record`, found `Map<string, i32>`",
        ),
        (
            "const b: boolean = i in r;",
            "expected `string`, found `i32`",
        ),
        ("const b: i32 = t in r;", "expected `i32`, found `boolean`"),
        (
            "console.log(r);",
            "a `Record` cannot be printed yet: print `Object.keys(r)` or its values",
        ),
        (
            "console.log([r]);",
            "a `Record` cannot be printed yet: print `Object.keys(r)` or its values",
        ),
        (
            "console.log(new Holder());",
            "a `Record` cannot be printed yet: print `Object.keys(r)` or its values",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
}

#[test]
fn records_are_accepted() {
    expect_accepted(&source(
        "r[t] = (r[t] ?? 0) + 1; const x: Record<string, string> = { a: t, \"b-c\": t }; \
         const k: string[] = Object.keys(r); const v: i32[] = Object.values(r); \
         for (const key of Object.keys(r)) { i = r[key] ?? 0; } const e: Record<string, i32[]> = {}; \
         if (t in r) { delete r[t]; } const has: boolean = \"a\" in r && !(t in r); delete r[\"b\"];",
    ));
}
