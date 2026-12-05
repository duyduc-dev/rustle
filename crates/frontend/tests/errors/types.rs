//! Types and unions.

use super::expect_body_error;
use super::expect_error;
use super::message;
use tsrs_frontend::parse;

#[test]
fn rejects_unsupported_types() {
    expect_error(
        "function f(s: symbol): void {}",
        "t.ts:1:15: error: unsupported type",
    );
    expect_body_error("let x: void = 1;", "unsupported type");
    expect_body_error("let x: Foo = 1;", "cannot find type `Foo`");
    // An object type written inline is a type now: the checker rejects the `1`.
    expect_body_error(
        "let x: { (a: number): number } = 1;",
        "an interface with a call signature can have nothing else yet",
    );
    expect_body_error("let x: i32<number> = 1;", "unsupported type");
}

#[test]
fn rejects_unsupported_unions() {
    let mixed = "a union can combine either `number`, `i32`, `string` and `boolean`, or object \
                 types with a `kind`";
    expect_body_error("let a: number | number[] = 1;", mixed);
    expect_body_error("let a: (() => void) | string = \"\";", mixed);
    expect_body_error(
        "let a: number | i32 = 1;",
        "`number` and `i32` cannot be in one union: `typeof` calls both \"number\"",
    );
    expect_body_error("let a: null | null = null;", "a type cannot be only `null`");
    expect_body_error(
        "let a: \"x\" | number = \"x\";",
        "literal texts can only be joined with each other, `string` and `null`",
    );
    expect_body_error(
        "let a: true = true;",
        "only a string or a number can be a literal type",
    );
    expect_body_error(
        "const t: string = typeof n;",
        "`typeof` can only be used in a check such as `typeof value === \"string\"`",
    );
    let tags = "`typeof` can only be compared with `\"number\"`, `\"string\"` or `\"boolean\"`";
    expect_body_error("if (typeof n === \"object\") {}", tags);
    expect_body_error("if (typeof n === \"i32\") {}", tags);
    expect_body_error("if (typeof n === n) {}", tags);
}

#[test]
fn unions_are_the_same_however_written() {
    let program = parse(
        "t.ts",
        "function f(a: string | number, b: (number | string) | null, c: number | number): void {}",
    )
    .unwrap();
    let types: Vec<String> = program.functions[0]
        .params
        .iter()
        .map(|param| format!("{:?}", param.ty))
        .collect();
    assert_eq!(
        types,
        [
            "Union([Number, String])",
            "Nullable(Union([Number, String]), Null)",
            "Number"
        ]
    );
}

#[test]
fn rejects_unsupported_object_unions() {
    let shapes = "interface C { kind: \"c\"; } interface P { x: number; } class K {}";
    let cases = [
        (
            "type U = C | P;",
            "`P` cannot be in a union without a `kind`",
        ),
        ("type U = C | K;", "class `K` cannot be in a union yet"),
        (
            "interface D { kind: \"c\"; } type U = C | D;",
            "`C` and `D` have the same `kind`, \"c\"",
        ),
        (
            "class L { kind: \"l\"; constructor() { this.kind = \"l\"; } }",
            "only interfaces and object types can have a literal `kind`",
        ),
        (
            "interface D { kind: \"d\" | \"e\"; } interface E { kind: \"f\"; } type U = D | E;",
            "`D` cannot be in a union without a `kind`",
        ),
        (
            "interface D { kind: \"d\"; } type NumberOrString = C | D;",
            "`NumberOrString` is a reserved type name",
        ),
    ];
    for (source, expected) in cases {
        assert_eq!(message(&format!("{shapes} {source}")), expected, "{source}");
    }
}

#[test]
fn type_names_are_followed() {
    let program = parse(
        "t.ts",
        "type Shape = Round | B; type Round = A | C; interface A { kind: \"a\"; } \
         interface B { kind: \"b\"; } type C = { kind: \"c\" }; type Id = number | string; \
         function f(s: Shape | null, i: Id): void {}",
    )
    .unwrap();
    let types: Vec<String> = program.functions[0]
        .params
        .iter()
        .map(|param| format!("{:?}", param.ty))
        .collect();
    assert_eq!(
        types,
        [
            "Nullable(Tagged([\"A\", \"B\", \"C\"]), Null)",
            "Union([Number, String])"
        ]
    );
    let tags: Vec<_> = program.types.iter().map(|t| t.tag.clone()).collect();
    assert_eq!(tags, ["a", "b", "c"].map(|tag| Some(tag.to_string())));
}

#[test]
fn texts_are_the_same_however_written() {
    let program = parse(
        "t.ts",
        "type A = \"b\" | \"a\"; function f(a: A, b: A | \"c\" | \"a\" | null, c: \"x\" | string): void {}",
    )
    .unwrap();
    let types: Vec<String> = program.functions[0]
        .params
        .iter()
        .map(|param| format!("{:?}", param.ty))
        .collect();
    assert_eq!(
        types,
        [
            "Text([\"a\", \"b\"])",
            "Nullable(Text([\"a\", \"b\", \"c\"]), Null)",
            "String"
        ]
    );
}
