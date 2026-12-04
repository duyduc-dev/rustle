//! Generic arrow functions held in a top-level `const`.

use super::message;
use tsrs_frontend::parse;

#[test]
fn what_a_generic_arrow_may_not_be() {
    for (source, expected) in [
        (
            "export const f = <T>(x: T): T => x;",
            "a generic function cannot be exported to JavaScript",
        ),
        (
            "const f = <T>(x: T, y: number = 1): T => x;",
            "a generic function cannot have default or rest parameters yet",
        ),
        (
            "const f = <T>(x: T) => x;",
            "this arrow function needs a return type annotation",
        ),
        (
            "function g(): void { const f = <T>(x: T): T => x; }",
            "generic functions are not supported yet",
        ),
    ] {
        assert_eq!(message(source), expected, "{source}");
    }
}

#[test]
fn a_generic_arrow_is_accepted() {
    for source in [
        "const f = <T>(x: T): T => x; function g(): number { return f(1); }",
        "const f = <T extends number>(x: T): T => x, h = <U>(y: U): U => y;",
    ] {
        assert!(parse("t.ts", source).is_ok(), "{source}");
    }
}
