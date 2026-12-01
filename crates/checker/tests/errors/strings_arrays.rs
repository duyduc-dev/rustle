//! Strings and arrays.

use super::errors;
use super::expect_accepted;

#[test]
fn strings() {
    let source = |body: &str| {
        format!("function g(s: string, n: number, i: i32, b: boolean): void {{ {body} }}")
    };
    let cases = [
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
            "s = s.codePointAt(0);",
            "method `codePointAt` is not supported on `string`",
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
            "n.toPrecision(2);",
            "method `toPrecision` is not supported on `number`",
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
         const parts: string[] = s.split(\",\"); \
         s = s.charAt(n) + (s.at(i) ?? \"-\") + s.substring(n) + s.substring(i, n); i = s.lastIndexOf(s) + s.lastIndexOf(s, n);",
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
        ("a.push(1, b);", "expected `number`, found `boolean`"),
        ("a.unshift(...i);", "expected `number` items, found `i32`"),
        ("a.push(...a, s);", "expected `number`, found `string`"),
        ("n = a.pop(1);", "`pop` expects 0 arguments, found 1"),
        ("a.fill(1);", "method `fill` is not supported on `number[]`"),
        (
            "a.splice();",
            "`splice` expects at least 1 argument, found 0",
        ),
        ("a.splice(s);", "expected `number`, found `string`"),
        (
            "n = a.at(0);",
            "expected `number`, found `number | undefined`",
        ),
        (
            "s = s.at(0);",
            "expected `string`, found `string | undefined`",
        ),
        ("n = a.at() ?? 0;", "`at` expects 1 argument, found 0"),
        ("n = a.at(s) ?? 0;", "expected `number`, found `string`"),
        ("n = a.at(0) ?? s;", "expected `number`, found `string`"),
        (
            "a = a.flat();",
            "`flat` does not work on items of type `number`",
        ),
        ("k = a.lastIndexOf(s);", "expected `number`, found `string`"),
        ("a.splice(0, 1, s);", "expected `number`, found `string`"),
        ("i = a.splice(0);", "expected `i32[]`, found `number[]`"),
        ("n = a.shift(1);", "`shift` expects 0 arguments, found 1"),
        ("i.unshift(n);", "expected `i32`, found `number`"),
        (
            "n = a.find((x: number): boolean => x > 0);",
            "expected `number`, found `number | undefined`",
        ),
        (
            "let m: number | null = a.find((x: number): number => x) ?? null;",
            "the callback of `find` must return a `boolean`",
        ),
        (
            "n = a.find((x: number): boolean => x > 0) ?? null;",
            "expected `number`, found `number | null`",
        ),
        (
            "k = a.indexOf();",
            "`indexOf` expects 1 to 2 arguments, found 0",
        ),
        ("k = a.indexOf(s);", "expected `number`, found `string`"),
        ("k = i.indexOf(n);", "expected `i32`, found `number`"),
        ("b = a.includes(n, s);", "expected `number`, found `string`"),
        ("s = a.join(n);", "expected `string`, found `number`"),
        ("a = a.slice(s);", "expected `number`, found `string`"),
        (
            "a = a.concat(n);",
            "expected `readonly number[]`, found `number`",
        ),
        (
            "a = a.concat(i);",
            "expected `readonly number[]`, found `i32[]`",
        ),
        (
            "a = a.reverse(1);",
            "`reverse` expects 0 arguments, found 1",
        ),
        (
            "let g: number[][] = []; k = g.indexOf(a);",
            "`indexOf` does not work on items of type `number[]`",
        ),
        (
            "let m: (number | string)[] = []; s = m.join();",
            "`join` does not work on items of type `number | string`",
        ),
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
            "for (const c of b) {}",
            "`for ... of`, `...` and `Array.from` need an array, a set or a string, not `boolean`",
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
         a.push(); a.push(1, k, ...a); k = i.unshift(...i, 2, 3); \
         let g: string[][] = [[], [s]]; g[0].push(s); s = g[1][0] + g[0].length;",
    ));
    expect_accepted(
        "interface Item { id: i32; }\n\
         class Shelf { find(id: i32): Item | null { return null; } }\n\
         function f(a: number[], i: i32[], s: (string | null)[], items: Item[], shelf: Shelf, e: HTMLElement[]): void {\n\
           let n: number | null = a.find((x: number): boolean => x > 0) ?? null;\n\
           n = i.find((x: i32, at: number): boolean => at > 1) ?? null;\n\
           const t: string | null = s.find((x: string | null): boolean => x === null) ?? null;\n\
           const m: number | string | null = i.find((x: i32): boolean => true) ?? null;\n\
           const item: Item | null = items.find((x: Item): boolean => x.id === 1) ?? null;\n\
           const second: Item | null = items.find((x: Item): boolean => x.id === 2) ?? null;\n\
           const other: Item = second ?? items[0];\n\
           const shelved: Item | null = shelf.find(1) ?? null;\n\
           let k: i32 = a.indexOf(1) + a.indexOf(1, 2.5) + i.indexOf(2, 1) + s.indexOf(null) + items.indexOf(items[0]);\n\
           const b: boolean = a.includes(0) && s.includes(\"a\", 1) && e.includes(e[0]);\n\
           const text: string = a.join() + s.join(\", \") + i.join(\"\") + [true].join();\n\
           a.sort((x: number, y: number): number => x - y).reverse();\n\
           items.sort((x: Item, y: Item): i32 => x.id - y.id);\n\
           const copy: number[] = a.slice().slice(1).slice(0, -1).concat().concat(a, [], [1, 2]);\n\
         }",
    );
}

#[test]
fn exports_pass_arrays_of_simple_values() {
    for signature in [
        "(a: number[], b: i32[]): void {}",
        "(a: boolean[]): string[] { return []; }",
    ] {
        expect_accepted(&format!("export function g{signature}"));
    }
    for signature in [
        "(a: number[][]): void {}",
        "(a: (number | null)[]): void {}",
        "(a: (\"on\" | \"off\")[]): void {}",
        "(a: string[] | null): void {}",
        "(a?: i32[]): void {}",
        "(): number[][] { return []; }",
    ] {
        let found = errors(&format!("export function g{signature}"));
        assert_eq!(
            found[0].message,
            "exported function `g` cannot take or return an object, a function, a union, or an \
             array of anything but numbers, booleans and strings",
            "{signature}"
        );
    }
    let found = errors("export function g(a: number[] = [1]): void {}");
    assert_eq!(
        found[0].message,
        "exported function `g` cannot give an array a default value yet"
    );
    expect_accepted("function g(a: number[][] = [[1]]): number[][] { return a; }");
}

#[test]
fn locale_compare_takes_one_string() {
    let source = |body: &str| format!("function f(s: string, n: i32): number {{ return {body}; }}");
    for (body, message) in [
        (
            "s.localeCompare()",
            "`localeCompare` expects 1 argument, found 0",
        ),
        (
            "s.localeCompare(s, \"de\")",
            "`localeCompare` expects 1 argument, found 2",
        ),
        ("s.localeCompare(n)", "expected `string`, found `i32`"),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
}

/// The frontend lets a spread through for any call of the program's own code:
/// the checker says where it may stand.
#[test]
fn spread_arguments_have_places() {
    let rest = "function r(a: i32, ...more: i32[]): void {} class S { m(n: i32): void {} } ";
    for (body, message) in [
        ("s.m(...a);", MESSAGE),
        ("n = a.concat(...a).length;", MESSAGE),
        ("r(...a);", "`...` can only fill the rest parameter of `r`"),
        ("r();", "`r` expects at least 1 argument, found 0"),
        ("r(1, ...w);", "expected `i32` items, found `string`"),
        ("r(1, \"x\");", "expected `i32`, found `string`"),
        (
            "const g: (a: i32) => void = r;",
            "`r` has a rest parameter, so it cannot be used as a value yet",
        ),
    ] {
        let source =
            format!("{rest}function f(s: S, a: i32[], n: i32, w: string[]): void {{ {body} }}");
        let found = errors(&source);
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
    expect_accepted(&format!(
        "{rest}function f(a: i32[]): void {{ r(1); r(1, 2, ...a, 3); }}"
    ));
}

const MESSAGE: &str = "`...` can only be used in an array, an object, `push`, `unshift` and the rest parameter of a function";
