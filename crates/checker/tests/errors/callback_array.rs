//! A callback may take the array itself as its last parameter.

use super::errors;
use super::expect_accepted;

#[test]
fn the_array_is_the_last_parameter() {
    expect_accepted(
        "function f(a: number[]): number[] { return a.filter((x, i, arr) => arr.indexOf(x) === i); }\n\
         function g(a: number[]): number { return a.reduce((t, x, i, arr) => t + x + arr.length, 0); }",
    );
    let found = errors(
        "function f(a: number[]): number[] { return a.filter((x, i, arr: string[]) => i > 0); }",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    let found = errors(
        "function f(a: number[]): number[] { return a.filter((x, i, arr, more) => i > 0); }",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    let found = errors(
        "function keep(x: number, i: number, a: number[]): boolean { return true; }\n\
         function f(a: number[]): number[] { return a.filter(keep); }",
    );
    assert_eq!(found.len(), 1, "{found:?}");
}
