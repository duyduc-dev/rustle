//! `JSON.parse`: what it can make.

use super::{errors, expect_accepted};

fn messages(source: &str) -> Vec<String> {
    errors(source).into_iter().map(|e| e.message).collect()
}

const DECLARATIONS: &str = "enum Color { Red, Green } enum Name { A = \"a\", B = \"b\" }\n\
    type Mode = \"on\" | \"off\";\n\
    interface Cfg { mode: Mode; color: Color; pair: [number, string]; }\n\
    interface P { x: number; } interface Q { x: number; y: number; }\n\
    interface Base { x: number; } interface Ext extends Base { y: number; }\n\
    class C { x: number = 1; }\n\
    class D { x: number = 1; } class E extends D { y: number = 1; }\n\
    interface Sh { kind: \"a\"; r: number; } interface Sq { kind: \"b\"; s: number; }\n";

#[test]
fn it_must_know_what_to_make() {
    for (body, message) in [
        (
            "const x = JSON.parse(s);",
            "`JSON.parse` needs to know what it makes: write the type, as in `const x: T = JSON.parse(text)`",
        ),
        (
            "JSON.parse(s);",
            "`JSON.parse` needs to know what it makes: write the type, as in `const x: T = JSON.parse(text)`",
        ),
        (
            "const x: number = JSON.parse(5);",
            "expected `string`, found `number`",
        ),
    ] {
        let source = format!("{DECLARATIONS}function f(s: string): void {{ {body} }}");
        assert_eq!(messages(&source), [message], "{body}");
    }
}

#[test]
fn what_it_cannot_make() {
    for (body, message) in [
        (
            "const x: C = JSON.parse(s);",
            "a class cannot be made by `JSON.parse`: its methods would be missing",
        ),
        (
            "const x: E = JSON.parse(s);",
            "a class cannot be made by `JSON.parse`: its methods would be missing",
        ),
        (
            "const x: Ext = JSON.parse(s);",
            "an interface that a class implements or extends cannot be made by `JSON.parse` yet",
        ),
        (
            "const x: Map<string, number> = JSON.parse(s);",
            "`JSON.parse` cannot make a `Map`: JSON has no such thing",
        ),
        (
            "const x: Set<number> = JSON.parse(s);",
            "`JSON.parse` cannot make a `Set`: JSON has no such thing",
        ),
        (
            "const x: number | undefined = JSON.parse(s);",
            "`JSON.parse` cannot make a value that may be `undefined`: JSON has no `undefined`",
        ),
        (
            "const x: [number, () => number] = JSON.parse(s);",
            "`JSON.parse` cannot make a function",
        ),
        (
            "const x: () => number = JSON.parse(s);",
            "`JSON.parse` cannot make a function",
        ),
    ] {
        let source = format!("{DECLARATIONS}function f(s: string): void {{ {body} }}");
        assert_eq!(messages(&source), [message], "{body}");
    }
}

#[test]
fn what_it_can_make() {
    expect_accepted(&format!(
        "{DECLARATIONS}function f(s: string): Q {{ \
         const a: P = JSON.parse(s); const b: number[] = JSON.parse(s); \
         const c: Record<string, P[]> = JSON.parse(s); const d: string | null = JSON.parse(s); \
         const e = JSON.parse(s) as P; const g: readonly number[] = JSON.parse(s); \
         const h: boolean = JSON.parse(s); const i: i32 = JSON.parse(s); \
         const u: (Sh | Sq)[] = JSON.parse(s); const v: number | string = JSON.parse(s); \
         const w: (number | string | boolean | null)[] = JSON.parse(s); const y: Sh | Sq | null = JSON.parse(s); \
         const t: [number, string] = JSON.parse(s); const m: Mode = JSON.parse(s); \
         const k: Color = JSON.parse(s); const n: Name[] = JSON.parse(s); \
         const o: Cfg = JSON.parse(s); const p: [Mode, Color[], P] | null = JSON.parse(s); \
         return JSON.parse(s); }}"
    ));
}
