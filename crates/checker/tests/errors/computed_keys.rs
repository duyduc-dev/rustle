//! `{ [key]: value }` is for a `Record`.

use super::errors;
use super::expect_accepted;

#[test]
fn computed_keys_are_for_records() {
    expect_accepted(
        "function f(k: string, n: i32): void { const r: Record<string, i32> = { [k]: 1, a: 2 };\n\
         const q: Record<number, i32> = { [n]: 1 }; }",
    );
    for (source, expected) in [
        (
            "interface P { a: i32 }\nfunction f(k: string): void { const p: P = { [k]: 1 }; }",
            "a computed key `[key]` is only supported where a `Record` is wanted",
        ),
        (
            "function f(k: string): void { const r: Record<\"a\" | \"b\", i32> = { [k]: 1, a: 1 }; }",
            "a computed key `[key]` needs a `Record` whose keys are any text or number",
        ),
        (
            "function f(k: boolean): void { const r: Record<string, i32> = { [k]: 1 }; }",
            "expected `string`",
        ),
    ] {
        let found = errors(source);
        assert!(!found.is_empty(), "{source}");
        assert!(found[0].message.contains(expected), "{source}: {found:?}");
    }
}
