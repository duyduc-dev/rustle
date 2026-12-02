//! Generic functions.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "function first<T>(items: T[]): T {{ return items[0]; }}\n\
         function same<T>(a: T, b: T): T {{ return a; }}\n\
         function make<T>(): T[] {{ const out: T[] = []; return out; }}\n\
         function convert<T, U>(items: T[], f: (item: T) => U): U[] {{ const out: U[] = []; return out; }}\n\
         function f(n: number, t: string, ns: number[], ts: string[]): void {{ {body} }}"
    )
}

#[test]
fn generic_calls_are_checked() {
    for (body, message) in [
        ("const x = make();", "cannot tell the type `T` of `make`"),
        (
            "const x = same(n, t);",
            "type argument `T` of `same` is `number`, but this is a `string`",
        ),
        (
            "const x = first<number, string>(ns);",
            "`first` expects 1 type argument, found 2",
        ),
        (
            "const x = first<number>(ts);",
            "expected `number[]`, found `string[]`",
        ),
        (
            "const x: string = first(ns);",
            "expected `string`, found `number`",
        ),
        ("const x = first(n);", "expected `T[]`, found `number`"),
        (
            "const x = convert(ns, (a: string): number => 1);",
            "type argument `T` of `convert` is `number`, but this is a `string`",
        ),
        ("const x = first();", "`first` expects 1 argument, found 0"),
    ] {
        let messages: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, [message], "body: {body}");
    }
}

#[test]
fn generic_calls_are_accepted() {
    expect_accepted(&source(
        "const a: number = first(ns); const b: string = first(ts); const c = same(1, 2); \
         const d: string[] = make<string>(); const e: string[] = convert(ns, (x: number): string => \"a\"); \
         const g = same<string>(t, \"b\"); n = first(ns) + first<number>(ns);",
    ));
}
