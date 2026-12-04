//! A getter and a setter may give a property of an interface.

use super::errors;
use super::expect_accepted;

#[test]
fn accessors_give_properties() {
    expect_accepted(
        "interface M { readonly a: i32; b: i32 }\n\
         class C implements M { get a(): i32 { return 1; } get b(): i32 { return 2; } set b(n: i32) {} }\n\
         function f(m: M): i32 { m.b = 3; return m.a + m.b; }",
    );
    for (class, expected) in [
        (
            "class C implements M { get a(): i32 { return 1; } get b(): i32 { return 2; } }",
            "`b` needs a setter",
        ),
        (
            "class C implements M { get a(): string { return \"x\"; } b: i32 = 1; }",
            "`a` is `string`, not `i32`",
        ),
        (
            "class C implements M { set a(n: i32) {} b: i32 = 1; }",
            "`a` has a setter but no getter",
        ),
    ] {
        let source = format!("interface M {{ readonly a: i32; b: i32 }}\n{class}");
        let found = errors(&source);
        assert_eq!(found.len(), 1, "{class}: {found:?}");
        assert!(found[0].message.ends_with(expected), "{class}: {found:?}");
    }
}

#[test]
fn a_base_class_may_have_accessors() {
    expect_accepted(
        "abstract class A { get n(): i32 { return 1; } set n(v: i32) {} abstract f(): i32; }\n\
         class B extends A { f(): i32 { return this.n; } }\n\
         function g(a: A): i32 { a.n = 2; return a.n; }",
    );
}
