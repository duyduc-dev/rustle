//! Interfaces, classes and `type` declarations.

use super::message;

#[test]
fn rejects_unsupported_type_declarations() {
    let cases = [
        (
            "type A<T extends number> = T[];",
            "a constraint on a type parameter of a class or interface is not supported yet",
        ),
        (
            "type A<T> = T[]; function f(a: A): void {}",
            "`A` expects 1 type argument, found 0",
        ),
        (
            "type A<T> = T[]; function f(a: A<number, string>): void {}",
            "`A` expects 1 type argument, found 2",
        ),
        (
            "type A<T> = B<T>; type B<T> = A<T>;",
            "type `B` refers to itself",
        ),
        (
            "interface A { f(); }",
            "method `f` needs a return type annotation",
        ),
        (
            "interface A { f(): void; f(n: i32): void; }",
            "`f` is declared twice",
        ),
        (
            "interface A { [key: string]: i32; }",
            "interfaces can only declare properties and methods so far",
        ),
        ("interface A { x; }", "property `x` needs a type annotation"),
        ("interface A { x: i32; x: i32; }", "`x` is declared twice"),
        ("type A = B; type B = A;", "type `B` refers to itself"),
        (
            "type A = number; interface A {}",
            "type `A` is declared twice",
        ),
        (
            "interface A {} interface A {}",
            "type `A` is declared twice",
        ),
        ("class A {} function A(): void {}", "`A` is declared twice"),
        ("interface Str {}", "`Str` is a reserved type name"),
        ("class Rc {}", "`Rc` is a reserved type name"),
        ("class JsValue {}", "`JsValue` is a reserved type name"),
        ("interface JsCast {}", "`JsCast` is a reserved type name"),
        ("interface u8 {}", "`u8` is a reserved type name"),
        ("interface std {}", "`std` is a reserved type name"),
        (
            "export class A {}",
            "classes cannot be exported to JavaScript yet",
        ),
        ("class A { x = []; }", "field `x` needs a type annotation"),
        (
            "class A { x = foo(); } function foo(): i32 { return 1; }",
            "field `x` needs a type annotation",
        ),
        (
            "class A { #x: i32 = 0; }",
            "`#` names are not supported: use `private`",
        ),
        (
            "class A { x: i32 = 0; override f(): void {} }",
            "this member cannot have an `override` modifier: its class does not extend another",
        ),
        (
            "class A { protected static x: i32 = 0; }",
            "`protected` is not supported on `static` members",
        ),
        (
            "class A { x: i32 = 0; x(): void {} }",
            "`x` is declared twice",
        ),
        (
            "class A { x: i32 = this.y; y: i32 = 0; }",
            "`this` can only be used in a method or constructor",
        ),
        // A field initializer may not use a constructor parameter, as in TS.
        (
            "class A { x: i32 = n; constructor(n: i32) {} }",
            "`n` is used before its declaration",
        ),
        (
            "function f(): void { this.x = 1; }",
            "`this` can only be used in a method or constructor",
        ),
        (
            "class A {} function f(): void { A(); }",
            "`A` is a class: write `new A(...)`",
        ),
        (
            "interface A {} function f(): void { new A(); }",
            "`A` is an interface: write an object literal `{ ... }`",
        ),
        (
            "function f(): void { new Missing(); }",
            "cannot find class `Missing`",
        ),
        (
            "interface A {} function f(): void { const b: A = { get go(): i32 { return 1; } }; }",
            "getters and setters in object literals are not supported: use a class",
        ),
        (
            "interface A { n: i32; go(): i32; } function f(): void { const b: A = { n: 1, go() { return this.n; } }; }",
            "`this` cannot be used in a method of an object literal",
        ),
        (
            "class C { x: i32 = 1; m(): void { const b: A = { go() { return this.x; } }; } } interface A { go(): i32; }",
            "`this` cannot be used in a method of an object literal",
        ),
        (
            "interface A { go(): void; } function f(): void { const b: A = { async go() {} }; }",
            "async functions are not supported yet",
        ),
    ];
    for (source, expected) in cases {
        assert_eq!(message(source), expected, "{source}");
    }
}

#[test]
fn destructured_parameters_have_rules() {
    let plain = "nested patterns are not supported in a destructuring";
    for (source, message) in [
        ("function f({ a: { b } }: P): void {}", plain),
        ("function f([[a]]: number[][]): void {}", plain),
        (
            "function f({ a, ...rest }: P): void {}",
            "`...` is not supported in an object pattern",
        ),
        (
            "function f({ a }): void {}",
            "a destructured parameter needs a type annotation, as in `{ a }: T`",
        ),
        (
            "function f({ a }: P, a: number): void {}",
            "`a` is already declared in this scope",
        ),
        (
            "function f({ a }: P): void { const a: number = 1; }",
            "`a` is already declared in this scope",
        ),
        (
            "function f({ a }: P, b: number = a): void {}",
            "`a` is used before its declaration",
        ),
    ] {
        let source = format!("interface P {{ a: number }}\n{source}");
        match tsrs_frontend::parse("t.ts", &source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}

#[test]
fn getters_and_setters_have_rules() {
    for (source, message) in [
        (
            "class D { set a(v: i32) {} set a(v: i32) {} }",
            "`a` is declared twice",
        ),
        (
            "class D { get a(): i32 { return 1; } get a(): i32 { return 1; } }",
            "`a` is declared twice",
        ),
        (
            "class D { a: i32 = 0; get a(): i32 { return 1; } }",
            "`a` is declared twice",
        ),
        (
            "class D { get a(): i32 { return 1; } a(): void {} }",
            "`a` is declared twice",
        ),
        (
            "class D { static get a(): i32 { return 1; } }",
            "`static` getters and setters are not supported yet",
        ),
        (
            "class D { get a() { return 1; } }",
            "function `a` needs a return type annotation",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}

#[test]
fn a_field_with_a_plain_value_needs_no_annotation() {
    for source in [
        "class A { x = 0; y = -1.5; s = \"a\"; t = `b`; b = false; private n = 3; }",
        "class A { m = new Map<string, i32>(); z = new Set<string>(); }",
    ] {
        assert!(tsrs_frontend::parse("t.ts", source).is_ok(), "{source}");
    }
}

#[test]
fn parameter_properties_have_rules() {
    let cases = [
        (
            "class A { constructor(private x: i32) {} private x: i32 = 0; }",
            "`x` is declared twice",
        ),
        (
            "class A { constructor(private x: i32, public x: i32) {} }",
            "`x` is already declared in this scope",
        ),
        (
            "class A { constructor(override x: i32) {} }",
            "`override` is not supported",
        ),
        // `oxc` refuses these two itself.
        (
            "class A { m(private x: i32): void {} }",
            "'private' modifier cannot appear on a parameter.",
        ),
        (
            "function f(readonly x: i32): void {}",
            "'readonly' modifier cannot appear on a parameter.",
        ),
    ];
    for (source, expected) in cases {
        assert_eq!(message(source), expected, "{source}");
    }
}

#[test]
fn parameter_properties_are_accepted() {
    for source in [
        "class A { constructor(private x: i32, public readonly y: string, readonly z: i32 = 3) {} }",
        "class A { constructor(protected x: i32) {} protected y: i32 = 0; protected f(): void {} }",
        "class B { x: i32 = 0; } class A extends B { override x: i32 = 1; }",
        "class A { n: i32 = 1; constructor(public x?: i32) {} }",
    ] {
        assert!(tsrs_frontend::parse("t.ts", source).is_ok(), "{source}");
    }
}
