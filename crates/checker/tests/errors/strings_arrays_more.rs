//! Strings and arrays (more).

use super::errors;
use super::expect_accepted;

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
