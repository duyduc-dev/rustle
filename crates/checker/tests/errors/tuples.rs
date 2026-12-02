//! Tuples: `[number, string]`.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "interface P {{ x: i32; }}\n\
         function f(p: [number, string], q: [number, string], r: [string, number], n: number, i: i32, a: [number, string][], t: string, m: Map<string, [number, string]>): void {{ {body} }}"
    )
}

#[test]
fn tuples_are_checked() {
    for (body, message) in [
        (
            "n = p[2];",
            "a `[number, string]` has no item `2`: it has 2 items",
        ),
        (
            "n = p[-1];",
            "an item of a tuple is read with a number that is written out: `p[0]`",
        ),
        (
            "n = p[n];",
            "an item of a tuple is read with a number that is written out: `p[0]`",
        ),
        ("n = p[1];", "expected `number`, found `string`"),
        ("p[0] = t;", "expected `number`, found `string`"),
        (
            "const x: [number, string] = [1];",
            "expected 2 items, found 1",
        ),
        (
            "const x: [number, string] = [1, \"a\", 3];",
            "expected 2 items, found 3",
        ),
        (
            "const x: [number, string] = [1, 2];",
            "expected `string`, found `number`",
        ),
        (
            "const x: [number, string] = r;",
            "expected `[number, string]`, found `[string, number]`",
        ),
        (
            "const x: number[] = p;",
            "expected `number[]`, found `[number, string]`",
        ),
        (
            "p.push(1);",
            "method `push` is not supported on `[number, string]`",
        ),
        (
            "n = p.length;",
            "property `length` does not exist on `[number, string]`",
        ),
        (
            "for (const v of p) {}",
            "a `[number, string]` cannot be looped over: take its items apart with `const [a, b] = p`",
        ),
        (
            "const [u, v, w] = p;",
            "a `[number, string]` has no item `2`: it has 2 items",
        ),
        (
            "const x = [1, 2]; const y: [number, number] = x;",
            "expected `[number, number]`, found `number[]`",
        ),
        (
            "const same = p === q;",
            "comparing tuples is not supported yet",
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
fn tuples_are_accepted() {
    expect_accepted(&source(
        "const x: [number, string] = [1, \"a\"]; n = x[0]; t = x[1]; x[0] = n + 1; x[1] += \"b\"; \
         const [left, right] = p; n = left; t = right; \
         const ys: [number, string][] = [[1, \"a\"], [2, \"b\"]]; \
         a.push([3, \"c\"]); for (const [k, v] of a) { n = k; t = v; } \
         const first: [number, string] = a.at(0) ?? [0, \"\"]; \
         const found: [number, string] | undefined = m.get(t); \
         const maybe: [number, string] | null = n > 0 ? p : null; \
         const wide: [number, string, boolean] = [1, \"a\", true]; const quad: [i32, i32, i32, i32] = [1, 2, 3, 4]; \
         const nested: [[number, number], string] = [[1, 2], \"a\"]; n = nested[0][1]; \
         const o: [P, string] = [{ x: 1 }, \"a\"]; i = o[0].x; \
         console.log(p); console.log(a);",
    ));
}

#[test]
fn a_tuple_does_not_cross_the_export_boundary() {
    for source in [
        "export function f(p: [number, string]): number { return p[0]; }",
        "export function f(): [number, string] { return [1, \"a\"]; }",
    ] {
        let messages: Vec<String> = errors(source).into_iter().map(|e| e.message).collect();
        assert_eq!(
            messages,
            [
                "exported function `f` cannot take or return an object, a function, a union, or an array of anything but numbers, booleans and strings"
            ],
            "{source}"
        );
    }
}
