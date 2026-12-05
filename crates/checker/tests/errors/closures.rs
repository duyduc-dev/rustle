//! Arrow functions.

use super::closure_source;
use super::errors;
use super::expect_accepted;

#[test]
fn closures_are_checked() {
    let cases = [
        ("k();", "`k` is not a function"),
        ("a[0]();", "a `i32` is not a function"),
        ("c.n();", "`n` is not a method"),
        ("double();", "`double` expects 1 argument, found 0"),
        (
            "let g: (x: i32) => i32 = double; g(n);",
            "expected `i32`, found `number`",
        ),
        (
            "let g: (x: number) => i32 = double;",
            "expected `(number) => i32`, found `(i32) => i32`",
        ),
        ("n = double;", "expected `number`, found `(i32) => i32`"),
        (
            "let g: () => void = (): void => { return k; };",
            "this arrow function returns `void`, so `return` cannot have a value",
        ),
        (
            "let g: () => i32 = (): i32 => { if (k > 0) { return k; } };",
            "this arrow function does not return a value on every path",
        ),
        (
            "let g: () => void = (): void => {}; k = g();",
            "this function does not return a value",
        ),
        (
            "let g: (() => void) | null = null; g();",
            "`g` may be `null`",
        ),
        (
            "if (c.run < c.run) {}",
            "operator `<` needs numbers, found `() => void` and `() => void`",
        ),
        (
            "let s: string = `${double}`;",
            "cannot turn `(i32) => i32` into text",
        ),
        (
            "let g: () => void = c.m;",
            "`m` is a method and can only be called",
        ),
        (
            "const cs: C[] = [c]; cs.sort();",
            "`sort` needs a function that compares two items",
        ),
        (
            "a.sort(double);",
            "`sort` needs a function that takes two `i32` items and returns a number, \
             found `(i32) => i32`",
        ),
        (
            "a.sort((x: i32, y: i32): boolean => x < y);",
            "`sort` needs a function that takes two `i32` items and returns a number, \
             found `(i32, i32) => boolean`",
        ),
        ("a.map(k);", "`map` needs a function, found `i32`"),
        (
            "a.map((x: number): number => x);",
            "the callback of `map` takes `number`, but the items are `i32`",
        ),
        (
            "a.map((x: i32, i: i32, all: i32[], more: i32): i32 => 1);",
            "the callback of `map` should take (item), (item, index) or (item, index, array)",
        ),
        (
            "a.map((x: i32): void => {});",
            "the callback of `map` must return a value",
        ),
        (
            "a.filter(double);",
            "the callback of `filter` must return a `boolean`",
        ),
        (
            "a.some((x: i32, i: string): boolean => true);",
            "the index of a callback is a number, not `string`",
        ),
        ("a.reduce();", "`reduce` expects 1 to 2 arguments, found 0"),
        (
            "a.reduce((t: i32, x: i32): number => n, 0);",
            "the callback of `reduce` must return `i32`, like its first parameter",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&closure_source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
    expect_accepted(&closure_source(
        "let total: number = 0; a.forEach((x: i32, i: number): void => { total += x * i; }); \
         const make: () => (() => i32) = (): (() => i32) => (): i32 => k; k = make()(); \
         c.run(); c.run = (): void => { c.n++; }; a = a.map(double).filter((x: i32): boolean => x > 0); \
         let g: ((x: i32) => i32) | null = null; g = double; k = g(k); \
         const all: ((x: i32) => i32)[] = [double, (x: i32): i32 => x]; k = all[0](all.length);",
    ));
}

#[test]
fn closures_and_null() {
    let source =
        |body: &str| format!("function f(x: i32 | null, y: i32 | null): void {{\n{body}\n}}");
    // A closure may assign `x` during any call, so checking it proves nothing.
    let found = errors(&source(
        "const clear: () => void = (): void => { x = null; };\n\
         if (x !== null) { clear(); let n: i32 = x; }",
    ));
    assert_eq!(found[0].message, "expected `i32`, found `i32 | null`");
    assert!(
        found[0]
            .help
            .as_deref()
            .unwrap()
            .contains("an arrow function assigns `x`")
    );
    // `y` never changes, so a check still holds inside a closure made after it.
    expect_accepted(&source(
        "if (y !== null) { const read: () => i32 = (): i32 => y; }",
    ));
    // `x` changes later, so the closure must check for itself.
    let found = errors(&source(
        "if (x !== null) { const read: () => i32 = (): i32 => x; } x = null;",
    ));
    assert_eq!(found[0].message, "expected `i32`, found `i32 | null`");
    expect_accepted(&source(
        "const read: () => i32 = (): i32 => { if (x !== null) { return x; } return 0; }; x = null;",
    ));
}

#[test]
fn this_in_a_constructor_closure() {
    let found = errors(
        "class C { a: i32; f: () => void; \
         constructor() { this.f = (): void => { this.a = 1; }; this.a = 0; } }",
    );
    assert_eq!(
        found[0].message,
        "`this` cannot be used until every field has a value"
    );
}

#[test]
fn exports_cannot_pass_functions() {
    let found = errors("export function g(f: () => void): void {}");
    assert_eq!(
        found[0].message,
        "exported function `g` cannot take or return an object, a function, a union, or an array of anything but numbers, booleans and strings"
    );
}
