//! A union told apart by `ok: true` and `ok: false`.

use super::errors;
use super::expect_accepted;

const TYPES: &str = "interface G { ok: true; v: i32 }\n\
                     interface B { ok: false; e: string }\n\
                     type R = G | B;\n";

#[test]
fn a_union_told_apart_by_a_boolean() {
    expect_accepted(&format!(
        "{TYPES}function f(r: R): i32 {{ if (r.ok) {{ return r.v; }} return r.e.length; }}\n\
         function g(r: R): i32 {{ return r.ok === true ? r.v : 0; }}\n\
         function h(r: R): string {{ return !r.ok ? r.e : \"\"; }}\n\
         function k(): R {{ return {{ ok: false, e: \"x\" }}; }}\n\
         function m(r: R): boolean {{ return r.ok; }}"
    ));
}

#[test]
fn mistakes_say_true_and_false() {
    for (body, expected) in [
        (
            "function f(): R { return { ok: \"true\", v: 1 }; }",
            "the `ok` here must be written as false or true",
        ),
        (
            "function f(r: R): i32 { return r.v; }",
            "check which it is first: `if (r.ok === true)`",
        ),
        (
            "function f(r: R): void { r.ok = false; }",
            "`ok` cannot be changed",
        ),
        (
            "function f(r: R): i32 { if (r.ok) { return r.e.length; } return 0; }",
            "does not exist on",
        ),
    ] {
        let found = errors(&format!("{TYPES}{body}"));
        assert!(!found.is_empty(), "{body}");
        assert!(
            found.iter().any(|e| e.message.contains(expected)
                || e.help.as_deref().is_some_and(|h| h.contains(expected))),
            "{body}: {found:?}"
        );
    }
}
