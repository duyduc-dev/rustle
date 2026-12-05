//! A function that returns `never` always throws.

use super::errors;
use super::expect_accepted;

#[test]
fn a_never_function_must_throw() {
    expect_accepted(
        "function fail(m: string): never { throw new Error(m); }\n\
         function again(m: string): never { fail(m); }\n\
         function f(n: number | null): number { if (n === null) fail(\"x\"); return n + (n > 0 ? 1 : fail(\"y\")); }",
    );
    for (source, expected) in [
        (
            "function f(): never { return; }",
            "never returns, so it cannot `return`",
        ),
        (
            "function f(n: i32): never { if (n > 0) { throw new Error(\"x\"); } }",
            "returns `never`, so every path must end in `throw`",
        ),
    ] {
        let found = errors(source);
        assert_eq!(found.len(), 1, "{source}: {found:?}");
        assert!(found[0].message.contains(expected), "{source}: {found:?}");
    }
}

#[test]
fn a_never_parameter_takes_what_tsc_has_ruled_out() {
    expect_accepted(
        "type K = \"a\" | \"b\";\n\
         function unexpected(x: never, where: string): never { throw new Error(`${where}: ${x}`); }\n\
         function f(k: K): number { if (k === \"a\") return 1; if (k === \"b\") return 2; return unexpected(k, \"f\"); }",
    );
    // Only a function that stays inside the program can take one.
    let found = errors("export function f(x: never): void { throw new Error(\"x\"); }");
    assert_eq!(found.len(), 1, "{found:?}");
}
