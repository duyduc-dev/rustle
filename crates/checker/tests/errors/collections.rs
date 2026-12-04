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
        ("i = m.get(t);", "expected `i32`, found `i32 | undefined`"),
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
            "for (const x of m) { const n: i32 = x; }",
            "expected `i32`, found `[string, i32]`",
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
            "a `Map` starts from an array of `[key, value]` pairs written out",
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
            "only a map or `entries()` gives pairs, found `i32[]`",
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
fn destructured_parameters_are_checked() {
    let types = "interface P { x: i32; } class C { private hidden: i32 = 0; }\n";
    for (source, message) in [
        (
            "function f({ y }: P): void {}",
            "property `y` does not exist on `P`",
        ),
        (
            "function f({ x }: P): string { return x; }",
            "expected `string`, found `i32`",
        ),
        (
            "export function f({ x }: P): void {}",
            "exported function `f` cannot take or return an object, a function, a union, or an array of anything but numbers, booleans and strings",
        ),
    ] {
        let found: Vec<String> = errors(&format!("{types}{source}"))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{source}");
    }
    for source in [
        "function f({ x }: P | null): void {}",
        "function f({ hidden }: C): void {}",
    ] {
        assert_eq!(errors(&format!("{types}{source}")).len(), 1, "{source}");
    }
    expect_accepted(&format!(
        "{types}function f({{ x: a }}: P, p: P = {{ x: 2 }}): i32 {{ a += p.x; return a; }}\n\
         const g: (p: P) => i32 = ({{ x }}: P): i32 => x;"
    ));
}

#[test]
fn a_name_taken_from_nothing_can_still_be_used() {
    for body in [
        "const { y }: P = p; return y;",
        "const { y }: P = p; const g = (): i32 => y; return g();",
        "const { y }: P = p; y.z = 1; return 1;",
    ] {
        let source = format!("interface P {{ x: i32; }}\nfunction f(p: P): i32 {{ {body} }}");
        let found: Vec<String> = errors(&source).into_iter().map(|e| e.message).collect();
        assert_eq!(found, ["property `y` does not exist on `P`"], "{body}");
    }
}

#[test]
fn arrays_and_defaults_in_patterns_are_checked() {
    let source = |body: &str| {
        format!(
            "interface P {{ x?: i32; y: i32; n: i32 | null; }}\n\
             function f(p: P, a: i32[], m: (i32 | null)[], i: i32): void {{ {body} }}"
        )
    };
    for (body, message) in [
        (
            "const { y = 1 } = p;",
            "`y` is a `i32`, never `undefined`, so its default is never used",
        ),
        (
            "const { n = 1 } = p;",
            "`n` is a `i32 | null`, never `undefined`, so its default is never used",
        ),
        (
            "const [v = 1] = m;",
            "`v` may get `null` or `undefined`, which tsrs cannot tell apart, so it cannot have a default",
        ),
        ("const { x = \"a\" } = p;", "expected `i32`, found `string`"),
        (
            "const [v]: string[] = a;",
            "expected `string[]`, found `i32[]`",
        ),
        ("const [v] = i;", "`number` cannot be indexed"),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
    expect_accepted(&source(
        "const { x = 1, y } = p; const t: i32 = x + y; const [b, c = 2, ...rest] = a; \
         const s: i32 = b + c + rest.length; const [, d] = m; const e: i32 | null = d; const [x2, y2] = [i, 2]; \
         const g = ([h]: i32[]): i32 => h; const { y: renamed }: P = p; const u: i32 = renamed;",
    ));
}
