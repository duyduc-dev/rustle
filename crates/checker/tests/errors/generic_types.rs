//! Generic classes and interfaces.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "class Box<T> {{ value: T; constructor(value: T) {{ this.value = value; }} get(): T {{ return this.value; }} }}\n\
         interface Pair<A, B> {{ first: A; second: B; }}\n\
         function wrap<T>(value: T): Box<T> {{ return new Box<T>(value); }}\n\
         function f(n: number, t: string): void {{ {body} }}"
    )
}

#[test]
fn generic_types_are_checked() {
    for (body, message) in [
        (
            "const b = new Box<number>(t);",
            "expected `number`, found `string`",
        ),
        (
            "const b: Box<string> = new Box<number>(1);",
            "expected `Box<string>`, found `Box<number>`",
        ),
        (
            "const b = new Box<number>(1); const s: string = b.get();",
            "expected `string`, found `number`",
        ),
        (
            "const b = new Box<number>(1); b.missing();",
            "method `missing` does not exist on `Box<number>`",
        ),
        (
            "const p: Pair<number, string> = { first: 1, second: 2 };",
            "expected `string`, found `number`",
        ),
        (
            "const b: Box<number> = wrap(t);",
            "expected `Box<number>`, found `Box<string>`",
        ),
    ] {
        let messages: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, [message], "body: {body}");
    }
}

#[test]
fn generic_types_are_accepted() {
    expect_accepted(&source(
        "const a = new Box<number>(n); const b = new Box<Box<string>>(new Box<string>(t)); \
         const c: Box<number> = wrap(n); const p: Pair<number, string> = { first: n, second: t }; \
         const x: number = a.get() + b.get().get().length + c.value + p.first;",
    ));
}
