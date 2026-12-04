//! Arrow functions that leave out their types.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "interface P {{ id: i32; name: string; }}\n\
         function f(a: i32[], items: P[], n: i32): void {{ {body} }}"
    )
}

#[test]
fn what_nothing_says_must_be_written() {
    for (body, message) in [
        (
            "const g = (x) => x;",
            "cannot tell the type of `x`: nothing here says it",
        ),
        (
            "const g = ({ id }) => id;",
            "cannot tell the type of this parameter: nothing here says it",
        ),
        (
            "a.forEach((x, i, all, more) => {});",
            "cannot tell the type of `more`: nothing here says it",
        ),
        (
            "const g = (v: i32) => { if (v > 0) return null; return v; };",
            "cannot tell what this arrow function returns from this value",
        ),
        (
            "const g = (v: i32) => { if (v > 0) return 1; return \"a\"; };",
            "expected `number`, found `string`",
        ),
        (
            "const g = (v: i32) => { if (v > 0) return 1; };",
            "this arrow function does not return a value on every path",
        ),
        ("a.filter((x) => x);", "expected `boolean`, found `i32`"),
        (
            "a.map((x) => console.log(x));",
            "the callback of `map` must return a value",
        ),
        (
            "a.forEach((x) => x);",
            "this arrow function returns nothing, so its body must do something",
        ),
        (
            "a.map((x) => x.name);",
            "property `name` does not exist on `i32`",
        ),
        (
            "const b: string[] = a.map((x) => x);",
            "expected `string`, found `i32`",
        ),
        // An untyped position is a `number`, as a variable would be.
        (
            "const b: i32[] = items.map((item, at) => at);",
            "expected `i32`, found `number`",
        ),
        (
            "const t: i32 = a.reduce((s, x) => s + x * 1.5, 0);",
            "expected `i32`, found `number`",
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
fn types_come_from_where_the_function_stands() {
    expect_accepted(&source(
        "const ids: i32[] = items.map((item) => item.id); const loose: number[] = items.map((item) => item.id); \
         const names: string[] = items.map(({ name }) => name); const t: i32 = a.reduce((s, x) => s + x, 0); \
         const u: number = a.reduce((s, x) => s + x, 0); const w: string = a.reduce((s, x) => s + x, \"\"); \
         a.forEach((x) => ids.push(x)); a.forEach((x) => (n += x)); a.sort((x, y) => x - y); \
         const g: (x: i32) => i32 = (x) => x; const m = new Map<string, i32>(); m.forEach((v, k) => names.push(k)); \
         const flat: i32[] = items.flatMap((item) => [item.id]); const h = (v: i32) => (v > 0 ? \"a\" : \"b\"); \
         const s: string = h(1); const nothing = () => {}; nothing(); const some: boolean = items.some((item) => item.id > n);",
    ));
}
