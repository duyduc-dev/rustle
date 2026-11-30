//! Strings and arrays.

use super::errors;
use super::expect_accepted;

#[test]
fn strings() {
    let source = |body: &str| {
        format!("function g(s: string, n: number, i: i32, b: boolean): void {{ {body} }}")
    };
    let cases = [
        (
            "if (s) {}",
            "a condition must be a `boolean`, found `string`",
        ),
        ("n = s;", "expected `number`, found `string`"),
        ("s = n;", "expected `string`, found `number`"),
        ("n += s;", "expected `number`, found `string`"),
        (
            "s = s - s;",
            "operator `-` needs numbers, found `string` and `string`",
        ),
        (
            "b = s < n;",
            "operator `<` needs numbers, found `string` and `number`",
        ),
        ("b = s === n;", "cannot compare `string` with `number`"),
        ("s = -s;", "operator `-` needs a number, found `string`"),
        (
            "s -= s;",
            "`s` is a `string`, so it can only be assigned with `=` or `+=`",
        ),
        (
            "n = n.length;",
            "property `length` does not exist on `number`",
        ),
        ("s = n[0];", "`number` cannot be indexed"),
        ("s = s[s];", "an index must be a number, found `string`"),
        ("s = s.slice(s);", "expected `number`, found `string`"),
        (
            "s = s.slice(1, 2, 3);",
            "`slice` expects at most 2 arguments, found 3",
        ),
        (
            "s = s.charAt(0);",
            "method `charAt` is not supported on `string`",
        ),
        ("s = s.trim(1);", "`trim` expects 0 arguments, found 1"),
        (
            "i = s.indexOf();",
            "`indexOf` expects 1 to 2 arguments, found 0",
        ),
        ("i = s.indexOf(n);", "expected `string`, found `number`"),
        ("s = s.repeat(s);", "expected `number`, found `string`"),
        (
            "n = s.charCodeAt();",
            "`charCodeAt` expects 1 argument, found 0",
        ),
        (
            "s = s.replace(s);",
            "`replace` expects 2 arguments, found 1",
        ),
        (
            "const p: string = s.split(s);",
            "expected `string`, found `string[]`",
        ),
        (
            "n.toFixed(2);",
            "method `toFixed` is not supported on `number`",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
    expect_accepted(&source(
        "s = s + n + i + b; s += 1; s += b; s = `${n}${i}${b}${s}`; s = n + \"\"; \
         b = s === s && s !== \"x\"; i = s.length; n = s.length / 2; s = s[i] + s[0] + s.slice(n, i); \
         b = s < s || s >= \"a\" && s.includes(s, n) && s.startsWith(s) && s.endsWith(s, i); \
         i = s.indexOf(s) + s.indexOf(s, 1.5); n = s.charCodeAt(0) + s.charCodeAt(i); \
         s = s.trim().trimStart().trimEnd().toUpperCase().toLowerCase(); \
         s = s.replace(s, s).replaceAll(\"a\", s).repeat(i).padStart(n).padEnd(i, s); \
         const parts: string[] = s.split(\",\");",
    ));
}

#[test]
fn string_help_texts() {
    let help = |body: &str| {
        errors(&format!(
            "function g(s: string, n: number): void {{ {body} }}"
        ))[0]
            .help
            .clone()
            .unwrap()
    };
    assert_eq!(
        help("if (s) {}"),
        "compare explicitly, for example `s !== \"\"`"
    );
    assert_eq!(help("s = n;"), "use a template literal: `${...}`");
}

#[test]
fn arrays() {
    let source = |body: &str| {
        format!(
            "function g(a: number[], i: i32[], s: string, n: number, k: i32, b: boolean): void {{ {body} }}"
        )
    };
    let cases = [
        ("a = i;", "expected `number[]`, found `i32[]`"),
        ("i = [n];", "expected `i32`, found `number`"),
        (
            "i = [1.5];",
            "`1.5` is not a whole number, so it cannot be an `i32`",
        ),
        ("a = [1, b];", "expected `number`, found `boolean`"),
        (
            "n = [].length;",
            "cannot tell the element type of an empty array",
        ),
        ("a.push(b);", "expected `number`, found `boolean`"),
        ("a.push();", "`push` expects 1 argument, found 0"),
        ("a.push(1, 2);", "`push` expects 1 argument, found 2"),
        ("n = a.pop(1);", "`pop` expects 0 arguments, found 1"),
        ("a.sort();", "method `sort` is not supported on `number[]`"),
        ("n = a[s];", "an index must be a number, found `string`"),
        ("a[b] = 1;", "an index must be a number, found `boolean`"),
        ("a[0] = s;", "expected `number`, found `string`"),
        ("i[0] += n;", "expected `i32`, found `number`"),
        (
            "i[0] /= 2;",
            "`/=` produces a `number`, which cannot be stored in an `i32` element",
        ),
        ("s[0] = s;", "strings cannot be changed"),
        ("n[0] = 1;", "`number` cannot be indexed"),
        (
            "if (a) {}",
            "a condition must be a `boolean`, found `number[]`",
        ),
        ("b = a === a;", "comparing arrays is not supported yet"),
        ("b = a === i;", "comparing arrays is not supported yet"),
        ("s = s + a;", "cannot turn `number[]` into text"),
        ("s += a;", "cannot turn `number[]` into text"),
        ("s = `${a}`;", "cannot turn `number[]` into text"),
        (
            "n = a + 1;",
            "operator `+` needs numbers, found `number[]` and `number`",
        ),
        (
            "a += 1;",
            "`a` is a `number[]`, so it can only be assigned with `=`",
        ),
        (
            "for (const c of s) {}",
            "`for ... of` works on arrays, found `string`",
        ),
        (
            "for (const x of a) { s = x; }",
            "expected `string`, found `number`",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
    expect_accepted(&source(
        "a = []; a = [n, k]; i = [1, k]; a.push(k); n = a.pop() + i.pop() + a[k] + a[n]; \
         a[0] += k; i[k]++; k = a.length + i.push(2); for (let x of i) { x += 1; n += x; } \
         let g: string[][] = [[], [s]]; g[0].push(s); s = g[1][0] + g[0].length;",
    ));
}

#[test]
fn exports_cannot_pass_arrays() {
    for signature in ["(a: number[]): void {}", "(): string[] { return []; }"] {
        let found = errors(&format!("export function g{signature}"));
        assert_eq!(
            found[0].message,
            "exported function `g` cannot take or return an array, an object, a function, a union or `null`"
        );
    }
    expect_accepted("function g(a: number[]): number[] { return a; }");
}
