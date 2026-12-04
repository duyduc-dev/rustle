//! `this` as the return type of a method.

use super::message;
use tsrs_frontend::parse;

#[test]
fn this_is_only_a_return_type() {
    for source in [
        "class A { x: this | null = null; }",
        "class A { f(a: this): void {} }",
        "function f(): this { return 1; }",
    ] {
        let found = message(source);
        assert!(
            found == "unsupported type" || found.contains("`this` as a type"),
            "{source}: {found}"
        );
    }
}

#[test]
fn a_method_may_return_this() {
    for source in [
        "class A { f(): this { return this; } }",
        "class A<T> { f(): this { return this; } }",
        "class A { f(): this { return this; } } class B extends A { g(): this { return this; } }",
    ] {
        assert!(parse("t.ts", source).is_ok(), "{source}");
    }
}
