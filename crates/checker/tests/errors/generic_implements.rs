//! A class that implements a generic interface must have what it declares.

use super::errors;
use super::expect_accepted;

#[test]
fn a_missing_method_is_found() {
    let source = "interface R<T> { get(): T; add(x: T): void }\n\
                  class A implements R<i32> { get(): i32 { return 1; } }\n\
                  function f(r: R<i32>): i32 { return r.get(); }\n\
                  function g(): i32 { return f(new A()); }";
    let found = errors(source);
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_wrong_type_is_found() {
    let source = "interface R<T> { get(): T }\n\
                  class A implements R<i32> { get(): string { return \"x\"; } }\n\
                  function f(r: R<i32>): i32 { return r.get(); }\n\
                  function g(): i32 { return f(new A()); }";
    assert_eq!(errors(source).len(), 1);
}

#[test]
fn a_generic_class_may_fix_the_type() {
    expect_accepted(
        "interface R<T> { get(): T }\n\
         class A<U> implements R<i32> { x: U; constructor(x: U) { this.x = x; } get(): i32 { return 1; } }\n\
         function f(r: R<i32>): i32 { return r.get(); }\n\
         function g(): i32 { return f(new A<string>(\"a\")); }",
    );
}
