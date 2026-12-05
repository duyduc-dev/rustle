//! `enum`: what is supported, and the errors for what is not.

use super::message;

#[test]
fn rejects_unsupported_enums() {
    let cases = [
        (
            "enum A { X = 1 + 1 }",
            "the value of an enum member must be a whole number or a text written out",
        ),
        (
            "enum A { X = 1.5 }",
            "the value of an enum member must be a whole number or a text written out",
        ),
        (
            "enum A { X = 3000000000 }",
            "the value of `X` does not fit in an `i32`",
        ),
        ("enum A { X, X }", "`X` is declared twice in the enum `A`"),
        (
            "enum A { X = 1, Y = \"y\" }",
            "an enum holds only numbers or only texts",
        ),
        (
            "enum A { X = \"x\", Y }",
            "`Y` needs a value: after a text, the numbers do not count on",
        ),
        (
            "export enum A { X }",
            "an enum cannot be exported to JavaScript yet",
        ),
        (
            "enum A { X } function f(): void { const x = A; }",
            "an enum can only be used through its members, as in `A.X`",
        ),
        (
            "enum A { X } function f(): void { const x = A.Y; }",
            "`Y` is not a member of the enum `A`",
        ),
        (
            "enum A { X } function f(): void { A.X = 2; }",
            "a member of an enum cannot be assigned",
        ),
        (
            "enum A { X = \"x\" } function f(n: number): void { const s = A[n]; }",
            "a string enum has no reverse lookup, as in `Dir[value]`",
        ),
        (
            "enum A { X } function f(): void { const k = Object.keys(A); }",
            "`Object.keys` of the number enum `A` is not supported: JS lists the numbers too",
        ),
        (
            "enum A { X } function f(): void { const k = Object.values(A); }",
            "`Object.values` of the number enum `A` is not supported: JS lists the numbers too",
        ),
        ("declare enum A { X }", "`declare` is not supported"),
        (
            "enum A { X } function f(): void { enum A { Y } }",
            "type `A` is declared twice",
        ),
        (
            "function f(): void { enum A { X } } function g(): void { enum A { Y } }",
            "type `A` is declared twice",
        ),
    ];
    for (source, expected) in cases {
        assert_eq!(message(source), expected, "{source}");
    }
}
