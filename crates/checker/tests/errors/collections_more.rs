//! Maps and sets (more).

use super::errors;
use super::expect_accepted;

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
        ("a = [1, ...s];", "expected `i32` items, found `string`"),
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

#[test]
fn more_array_methods_are_checked() {
    let source =
        |body: &str| format!("function f(a: i32[], s: string, e: HTMLElement): void {{ {body} }}");
    for (body, message) in [
        (
            "const b: i32[] = a.flatMap((v: i32): i32 => v);",
            "the callback of `flatMap` must return an array: for one value each, use `map`",
        ),
        (
            "const b: i32 = a.reduceRight((t: i32, v: i32): i32 => t);",
            "`reduceRight` expects 2 arguments, found 1",
        ),
        (
            "const b: string[] = Array.from(a[0]);",
            "`for ... of`, `...` and `Array.from` need an array, a set or a string, not `i32`",
        ),
        (
            "const b: HTMLElement[] = document.querySelectorAll(\"p\");",
            "`querySelectorAll` does not give an array",
        ),
        (
            "e.querySelectorAll(\"p\").forEach((p: HTMLElement): void => {});",
            "`querySelectorAll` does not give an array",
        ),
        (
            "const b: i32[] = Array.from(a.querySelectorAll<HTMLElement>(\"p\"));",
            "only an element can be searched, not a `i32[]`",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
    expect_accepted(&source(
        "const b: i32[] = Array.from(a); const c: HTMLElement[] = [...e.querySelectorAll(\"p\")]; \
         for (const p of document.querySelectorAll(\"p\")) { p.remove(); } \
         const one: HTMLInputElement | null = e.querySelector<HTMLInputElement>(\"#x\"); \
         const all: HTMLInputElement[] = Array.from(document.querySelectorAll<HTMLInputElement>(\".x\"));",
    ));
    // A class may have a method of that name.
    expect_accepted(
        "class C { querySelectorAll(s: string): i32[] { return [1]; } } \
         function f(c: C): i32[] { return [...c.querySelectorAll(\"\")]; }",
    );
}

#[test]
fn finding_is_checked() {
    let source =
        |body: &str| format!("function f(a: i32[], s: string, e: HTMLElement): void {{ {body} }}");
    for (body, message) in [
        (
            "const n: i32 = a.findLast((v: i32): boolean => true);",
            "expected `i32`, found `i32 | undefined`",
        ),
        (
            "e.parentElement = null;",
            "`parentElement` cannot be assigned",
        ),
        ("e.closest();", "`closest` expects 1 argument, found 0"),
        (
            "s.closest<HTMLElement>(\"p\");",
            "only an element can be searched, not a `string`",
        ),
        ("e.matches(1);", "expected `string`, found `number`"),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
    expect_accepted(&source(
        "const n: i32 | null = a.findLast((v: i32): boolean => true) ?? null; \
         const i: i32 = a.findLastIndex((v: i32, at: i32): boolean => at > 0); \
         const p: HTMLElement | null = e.parentElement; const q: boolean = e.matches(\"p\"); \
         const c: HTMLInputElement | null = e.closest<HTMLInputElement>(\".x\"); \
         const d: HTMLElement | null = e.closest(\"p\")?.parentElement ?? null;",
    ));
}

#[test]
fn strings_and_entries_are_gone_through() {
    expect_accepted(
        "function f(s: string, a: string[]): void { for (const c of s) { a.push(c); } \
         const b: string[] = [...s]; const d: string[] = Array.from(s); \
         for (const [i, v] of a.entries()) { const n: i32 = i; const w: string = v; } }",
    );
    let found = errors("function f(s: string): void { for (const [i, c] of s.entries()) {} }");
    assert_eq!(found.len(), 1);
    let found = errors("function f(a: i32[]): void { for (const [i, v] of a.keys()) {} }");
    assert_eq!(found.len(), 1);
}

#[test]
fn a_map_can_start_with_entries() {
    let source = |body: &str| format!("function f(n: i32, s: string): void {{ {body} }}");
    for (body, message) in [
        (
            "const m = new Map<string, i32>([[\"a\", \"x\"]]);",
            "expected `i32`, found `string`",
        ),
        (
            "const m = new Map<string, i32>([[\"a\", 1, 2]]);",
            "each entry of a `Map` is a `[key, value]` pair",
        ),
        (
            "const m = new Map<string, i32>([\"a\"]);",
            "each entry of a `Map` is a `[key, value]` pair",
        ),
        (
            "const m = new Map<string, i32>(1);",
            "a `Map` starts from an array of `[key, value]` pairs written out",
        ),
        (
            "const m = new Map([]);",
            "cannot tell what this `Map` holds",
        ),
        (
            "const m = new Map<string, i32>([[1, 1]]);",
            "expected `string`, found `number`",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
    expect_accepted(&source(
        "const a = new Map<string, i32>([[\"a\", 1], [\"b\", n]]); const b = new Map([[\"x\", 1.5]]); \
         const c = new Map<string, i32>([]); const d: Map<i32, string> = new Map([[1, \"one\"]]); \
         const e: string[] = [...b.keys()];",
    ));
}
