//! Variables at the top of a file.

#[test]
fn top_level_variables_have_rules() {
    for (source, message) in [
        ("var x: number = 1;", "use `const` or `let`"),
        ("const x = 1;", "variable `x` needs a type annotation"),
        ("let x: number;", "variable `x` needs an initial value"),
        (
            "const [a]: number[] = [1];",
            "destructuring is not supported yet",
        ),
        ("declare const x: number;", "`declare` is not supported"),
        (
            "const x: number = 1; const x: number = 2;",
            "`x` is declared twice",
        ),
        (
            "function x(): void {} const x: number = 1;",
            "`x` is declared twice",
        ),
        ("class X {} let X: number = 1;", "`X` is declared twice"),
        (
            "const a: number = b; const b: number = 1;",
            "`b` is used before its declaration",
        ),
        ("const a: number = a;", "`a` is used before its declaration"),
        (
            "const a: number = 1; function f(): void { a = 2; }",
            "cannot assign to `a` because it is a constant",
        ),
        (
            "const a: number = 1; function f(): void { const b: number = a; a++; }",
            "cannot assign to `a` because it is a constant",
        ),
        (
            "const a: number = 1; function f(): void { const b: number = a; const a: number = 2; }",
            "`a` is used before its declaration",
        ),
        (
            "export const x: number = 1;",
            "only functions can be exported for now",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}
