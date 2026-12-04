//! `keyof T` is the union of the names of the properties of `T`.

use super::{errors, expect_accepted};

const HEAD: &str = "interface P { x: number; y: number }\n\
                    interface Q extends P { z: number }\n\
                    class C { a: number = 0; private b: number = 0; m(): void {} }\n";

#[test]
fn keyof_is_the_names() {
    expect_accepted(&format!(
        "{HEAD}function f(p: keyof P, q: keyof Q, c: keyof C, r: Record<keyof P, number>): number {{ \
         const a: keyof P = \"x\"; const b: keyof Q = \"z\"; const d: keyof C = \"m\"; \
         return r[p] + (q === \"x\" ? 1 : 0) + (c === \"a\" ? 1 : 0); }}"
    ));
}

#[test]
fn keyof_refuses_other_names() {
    for (body, message) in [
        (
            "const k: keyof P = \"z\";",
            "\"z\" is not one of `\"x\" | \"y\"`",
        ),
        (
            "const k: keyof C = \"b\";",
            "\"b\" is not one of `\"a\" | \"m\"`",
        ),
        (
            "const k: keyof P = \"x\"; const n: number = k;",
            "expected `number`, found `string`",
        ),
    ] {
        let source = format!("{HEAD}function f(): void {{ {body} }}");
        let found = errors(&source);
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert_eq!(found[0].message, message, "{body}");
    }
}
