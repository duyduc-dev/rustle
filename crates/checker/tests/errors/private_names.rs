//! `#name` members are private ones.

use super::errors;
use super::expect_accepted;

#[test]
fn a_private_name_cannot_be_used_outside() {
    let source = "class A { #x: number = 1; get x(): number { return this.#x; } }\n\
                  function f(a: A): number { return a._x; }";
    let found = errors(source);
    assert_eq!(found.len(), 1);
    assert!(found[0].message.contains("private"), "{}", found[0].message);
}

#[test]
fn a_private_name_may_share_a_name_with_a_getter() {
    expect_accepted(
        "class A { #x: number = 1; get x(): number { return this.#x; } set x(v: number) { this.#x = v; } }\n\
         function f(a: A): number { a.x = 2; return a.x; }",
    );
}
