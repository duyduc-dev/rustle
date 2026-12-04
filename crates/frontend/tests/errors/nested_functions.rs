//! A function declared inside a function.

use super::message;

#[test]
fn local_functions_have_rules() {
    let body = |inner: &str| format!("function f(n: number): number {{ {inner} return n; }}");
    for (inner, expected) in [
        (
            "function g(k): number { return k; }",
            "a parameter of a function needs a type",
        ),
        (
            "function g(k: number) { return k; }",
            "function `g` needs a return type annotation",
        ),
        (
            "function g<T>(k: T): T { return k; }",
            "a generic function inside a function is not supported yet",
        ),
        (
            "async function g(k: number): Promise<number> { return k; }",
            "async functions are not supported yet",
        ),
        (
            "const r = g(1); function g(k: number): number { return k; }",
            "`g` is used before its declaration",
        ),
        (
            "function g(k: number): number { return h(k); } function h(k: number): number { return k; }",
            "`h` is used before its declaration",
        ),
        (
            "const g = (k) => g(k);",
            "a function that calls itself needs the types of its parameters and its result",
        ),
        (
            "const g = (k: number) => g(k);",
            "a function that calls itself needs the type of its result",
        ),
        (
            "const g = (k: number): number => k; g = (k: number): number => k;",
            "cannot assign to `g` because it is a constant",
        ),
    ] {
        assert_eq!(message(&body(inner)), expected, "{inner}");
    }
}
