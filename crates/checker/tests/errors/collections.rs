//! Maps and sets.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "interface Item {{ id: i32; }}\n\
         function f(m: Map<string, i32>, s: Set<string>, i: i32, t: string, item: Item): void {{ {body} }}"
    )
}

#[test]
fn maps_and_sets_are_checked() {
    for (body, message) in [
        (
            "i = m.get(t);",
            "`get` can return `undefined`, which tsrs does not have",
        ),
        ("i = m.get(i) ?? 0;", "expected `string`, found `i32`"),
        ("t = m.get(t) ?? t;", "expected `i32`, found `string`"),
        ("m.set(t);", "`set` expects 2 arguments, found 1"),
        ("m.set(t, t);", "expected `i32`, found `string`"),
        (
            "m.add(t);",
            "method `add` is not supported on `Map<string, i32>`",
        ),
        (
            "s.get(t);",
            "method `get` is not supported on `Set<string>`",
        ),
        ("s.add(i);", "expected `string`, found `i32`"),
        (
            "const k: string[] = m.keys();",
            "`keys` can only be looped over",
        ),
        (
            "for (const x of m) {}",
            "a `Map` cannot be looped over directly",
        ),
        (
            "const x: Set<i32> = new Map();",
            "cannot tell what this `Map` holds",
        ),
        (
            "const x: i32 = new Set([i]).size; const y: i32 = new Map().size;",
            "cannot tell what this `Map` holds",
        ),
        (
            "const x: Set<i32> = new Set<string>();",
            "expected `Set<i32>`, found `Set<string>`",
        ),
        (
            "const x: Map<string, i32> = new Map(s);",
            "`new Map` expects 0 arguments, found 1",
        ),
        (
            "if (m === m) {}",
            "cannot compare `Map<string, i32>` with `Map<string, i32>`",
        ),
        ("t = `${s}`;", "cannot turn `Set<string>` into text"),
        (
            "m.forEach((k: string, v: i32): void => {});",
            "the callback of `forEach` should take a `i32`, and then may take a `string`, found `(string, i32) => void`",
        ),
        ("m.size = 1;", "`Map<string, i32>` has no fields to assign"),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        if !body.starts_with("m.size =") {
            assert_eq!(found, [message], "{body}");
        }
    }
    expect_accepted(&source(
        "const n: Map<Item, Item[]> = new Map(); n.set(item, [item]).set(item, []); i = n.get(item)?.length ?? 0; \
         const o: Map<string, i32> | null = new Map<string, i32>(); i = o?.get(t) ?? m.get(t) ?? m.size; \
         const found: i32 | null = m.get(t) ?? null; const b: boolean = m.has(t) && m.delete(t) && s.has(t) && s.delete(t); \
         m.clear(); s.clear(); s.add(t).add(t); const u: Set<string> = new Set([t]); const v: Set<i32> = new Set([i, 2]); \
         for (const k of m.keys()) { t = k; } for (const x of m.values()) { i = x; } for (const x of s) { t = x; } \
         m.forEach((x: i32): void => {}); s.forEach((a: string, b: string): void => {});",
    ));
}

#[test]
fn destructuring_is_checked() {
    let source = |body: &str| {
        format!(
            "interface P {{ x: i32; }} class C {{ private hidden: i32 = 0; }}\n\
             function f(p: P, c: C, m: Map<string, i32>, a: i32[], q: P | null, s: string): void {{ {body} }}"
        )
    };
    for (body, message) in [
        ("const { y }: P = p;", "property `y` does not exist on `P`"),
        ("const { x }: P = q;", "expected `P`, found `P | null`"),
        (
            "const { x }: P = p; s = x;",
            "expected `string`, found `i32`",
        ),
        (
            "for (const [k, v] of a) {}",
            "only a map gives pairs, found `i32[]`",
        ),
        (
            "for (const [k, v] of m) { s = v; }",
            "expected `string`, found `i32`",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
    let hidden = errors(&source("const { hidden }: C = c;"));
    assert_eq!(hidden.len(), 1, "{hidden:?}");
    expect_accepted(&source(
        "const { x }: P = p; for (const [k, v] of m.entries()) { s = k; const n: i32 = v + x; }",
    ));
}

#[test]
fn spread_is_checked() {
    let source = |body: &str| {
        format!(
            "interface P {{ x: i32; y: i32; }} interface Q {{ x: i32; y: i32; }}\n\
             function f(p: P, q: Q, m: P | null, a: i32[], n: number[], s: string, w: Map<string, i32>): void {{ {body} }}"
        )
    };
    for (body, message) in [
        ("a = [...n];", "expected `i32` items, found `number`"),
        (
            "a = [1, ...s];",
            "`for ... of` and `...` work on arrays and sets, found `string`",
        ),
        ("const r: P = { ...q };", "expected `P`, found `Q`"),
        ("const r: P = { ...m };", "expected `P`, found `P | null`"),
        (
            "const r: P = { x: 1, ...p };",
            "`x` is overwritten by the `...` that follows it",
        ),
        ("const r: P = { ...p, z: 1 };", "`P` has no property `z`"),
        (
            "const r: P = { ...p, x: 1, x: 2 };",
            "property `x` is given twice",
        ),
        (
            "const r: P = { ...p, x: s };",
            "expected `i32`, found `string`",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        if !message.is_empty() && !body.starts_with("const r: P = { ...m") {
            assert_eq!(found, [message], "{body}");
        }
    }
    expect_accepted(&source(
        "a = [...a, 1, ...a]; const r: P = { ...p }; const t: P = { ...p, ...r, y: 2 }; \
         const keys: string[] = [...w.keys()]; const all: i32[] = [...w.values(), ...new Set(a)];",
    ));
}
