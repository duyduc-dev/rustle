//! `type Maybe<T> = T | null`: a generic name for another type.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "type Maybe<T> = T | null;\n\
         type List<T> = T[];\n\
         type Fn<A, B> = (x: A) => B;\n\
         type Grid<T> = List<List<T>>;\n\
         interface Box<T> {{ value: T; }}\n\
         type Boxes<T> = Box<T>[];\n\
         function first<T>(items: List<T>): Maybe<T> {{ return items.length > 0 ? items[0] : null; }}\n\
         function f(n: number, t: string): void {{ {body} }}"
    )
}

#[test]
fn generic_aliases_are_accepted() {
    expect_accepted(&source(
        "const a: Maybe<number> = null; const b: Maybe<string> = t; const c: List<number> = [n]; \
         const g: Grid<number> = [[n]]; const h: Fn<number, string> = (x: number): string => t; \
         const x: Maybe<number> = first(c); const bs: Boxes<number> = [{ value: n }]; \
         const m: Maybe<List<string>> = [t]; const k: Maybe<number> = first<number>([]);",
    ));
}

#[test]
fn generic_aliases_are_checked() {
    for (body, message) in [
        (
            "const a: Maybe<number> = t;",
            "expected `number`, found `string`",
        ),
        (
            "const c: List<string> = [n];",
            "expected `string`, found `number`",
        ),
        (
            "const x: number = first([n]);",
            "expected `number`, found `number | null`",
        ),
    ] {
        let messages: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, [message], "body: {body}");
    }
}
