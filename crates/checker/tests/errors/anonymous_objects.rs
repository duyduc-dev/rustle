//! An object literal that no type is written for.

use super::errors;
use super::expect_accepted;

#[test]
fn a_literal_is_its_own_shape() {
    expect_accepted(
        "function f(n: i32): i32 {\n\
           const o = { a: n, b: { c: \"x\" } };\n\
           let p = { x: 1, y: 2 };\n\
           p = { x: 3, y: 4 };\n\
           const rows = [{ id: 1 }, { id: n }];\n\
           return o.a;\n\
         }",
    );
}

#[test]
fn mistakes_show_the_shape() {
    for (body, expected) in [
        (
            "const o = { a: 1, b: { c: \"x\" } }; const s: string = o;",
            "found `{ a: number; b: { c: string } }`",
        ),
        (
            "const o = { a: 1 }; const n = o.zzz;",
            "property `zzz` does not exist on `{ a: number }`",
        ),
        (
            "const o = { name: \"a\" }; g(o);",
            "expected `N`, found `{ name: string }`",
        ),
        ("const o = { a: 1, a: 2 };", "property `a` is given twice"),
        ("const o = { a: null };", "`null` can only be used"),
    ] {
        let found = errors(&format!(
            "interface N {{ name: string }}\nfunction g(n: N): void {{}}\n\
             function f(): void {{ {body} }}"
        ));
        assert!(!found.is_empty(), "{body}");
        assert!(
            found.iter().any(|e| e.message.contains(expected)),
            "{body}: {found:?}"
        );
    }
}
