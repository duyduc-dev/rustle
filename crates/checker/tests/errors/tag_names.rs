//! A union may be told apart by `type`, `tag`, `status` or `variant`, as by `kind`.

use super::errors;
use super::expect_accepted;

const TYPES: &str = "interface A { type: \"a\"; n: i32 }\n\
                     interface B { type: \"b\" }\n\
                     type AB = A | B;\n";

#[test]
fn a_union_told_apart_by_type() {
    expect_accepted(&format!(
        "{TYPES}function f(x: AB): i32 {{ switch (x.type) {{ case \"a\": return x.n; case \"b\": return 0; }} }}\n\
         function g(x: AB): i32 {{ if (x.type === \"a\") {{ return x.n; }} return 1; }}\n\
         function h(): AB {{ return {{ type: \"b\" }}; }}\n\
         function k(x: AB): string {{ return x.type; }}"
    ));
}

#[test]
fn mistakes_name_the_property() {
    for (body, expected) in [
        (
            "function f(x: AB): void { x.type = \"b\"; }",
            "`type` cannot be changed",
        ),
        (
            "function f(): AB { return { type: \"c\" }; }",
            "the `type` here must be written as \"a\" or \"b\"",
        ),
        (
            "function f(): AB { return { n: 1 }; }",
            "this object needs a `type` to say which of",
        ),
        (
            "function f(x: AB): i32 { switch (x.kind) { case \"a\": return 1; default: return 0; } }",
            "`x` is told apart by `type`, not `kind`",
        ),
        (
            "function f(x: AB): i32 { switch (x.type) { case \"c\": return 1; default: return 0; } }",
            "`x.type` is never \"c\"",
        ),
    ] {
        let found = errors(&format!("{TYPES}{body}"));
        assert!(!found.is_empty(), "{body}");
        assert!(
            found.iter().any(|e| e.message.contains(expected)),
            "{body}: {found:?}"
        );
    }
}
