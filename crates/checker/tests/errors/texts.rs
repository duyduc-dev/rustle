//! Types made of literal texts, and `switch` on a string.

use crate::{errors, expect_accepted};

fn source(body: &str) -> String {
    format!(
        "type Mode = \"on\" | \"off\"; type More = Mode | \"auto\"; interface P {{ mode: Mode; }}\n\
         function t(m: Mode): void {{}}\n\
         function f(m: Mode, more: More, s: string, o: Mode | null, list: Mode[], p: P, n: i32): void {{ {body} }}"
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
fn only_the_listed_texts_fit() {
    let expected = "expected `\"off\" | \"on\"`, found `string`";
    expect_one("t(\"of\");", "\"of\" is not one of `\"off\" | \"on\"`");
    expect_one("t(s);", expected);
    expect_one("m = s;", expected);
    expect_one("t(\"o\" + \"n\");", expected);
    expect_one("const q: P = { mode: s };", expected);
    expect_one("list.push(s);", expected);
    expect_one(
        "t(more);",
        "expected `\"off\" | \"on\"`, found `\"auto\" | \"off\" | \"on\"`",
    );
    expect_one(
        "const a: string[] = list;",
        "expected `string[]`, found `(\"off\" | \"on\")[]`",
    );
}

#[test]
fn a_few_texts_cannot_be_compared_with_others() {
    expect_one("if (m === \"of\") {}", "`m` is never \"of\"");
    expect_one("if (\"auto\" !== p.mode) {}", "`p.mode` is never \"auto\"");
    expect_one("if (o === \"x\") {}", "`o` is never \"x\"");
    expect_accepted(&source(
        "if (m === \"on\" || o !== \"off\" || s === \"any\" || more === m) {}",
    ));
}

#[test]
fn switch_on_a_string_is_checked() {
    expect_one("switch (m) { case \"of\": break; }", "`m` is never \"of\"");
    expect_one(
        "switch (s) { case \"a\": break; case \"a\": break; }",
        "\"a\" has a `case` already",
    );
    expect_one(
        "switch (n) { case \"a\": break; }",
        "`switch` needs a string, found `i32`",
    );
    expect_one(
        "switch (s) { case \"a\": t(m); case \"b\": break; }",
        "this `case` runs into the next one",
    );
    assert_eq!(
        errors(&source("switch (o) { case \"on\": break; }")).len(),
        1
    );
}

#[test]
fn a_switch_over_every_text_returns() {
    let both = "type M = \"a\" | \"b\"; function f(m: M): i32 { switch (m) { \
                case \"a\": return 1; case \"b\": return 2; } }";
    expect_accepted(both);
    let one = "type M = \"a\" | \"b\"; function f(m: M): i32 { switch (m) { \
               case \"a\": return 1; } }";
    assert_eq!(
        errors(one)[0].message,
        "function `f` does not return a value on every path"
    );
    let any = "function f(m: string): i32 { switch (m) { case \"a\": return 1; } }";
    assert_eq!(errors(any).len(), 1);
}

#[test]
fn texts_are_strings_where_strings_are_wanted() {
    expect_accepted(&source(
        "const a: string = m; const b: string | null = o; const c: More = m; const d: More | null = o; \
         const e: string = m + more + `${m}` + m.toUpperCase(); const g: i32 = m.length; \
         const h: Mode = o ?? \"on\"; t(`on`); const i: string = o ?? \"none\"; const j: More = o ?? \"auto\"; \
         const k: string | number = m; const w: Map<Mode, More> = new Map(); w.set(m, m); \
         const x: More = w.get(m) ?? \"auto\"; const y: Mode | null = list.at(0) ?? null; \
         const z: string = list.join() + list[0]; t(n > 0 ? \"on\" : m); list.sort((q: Mode, r: Mode): number => 0);",
    ));
}
