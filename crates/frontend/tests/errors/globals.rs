//! Variables at the top of a file.

#[test]
fn top_level_variables_have_rules() {
    for (source, message) in [
        ("var x: number = 1;", "use `const` or `let`"),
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
            "only functions can be exported to JavaScript for now",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}

#[test]
fn for_in_takes_one_name() {
    use super::expect_body_error;
    for (body, message) in [
        (
            "const r: Record<string, number> = {}; for (const [a, b] in r) {}",
            "the loop variable of `for ... in` is a name: `for (const key in record)`",
        ),
        (
            "const r: Record<string, number> = {}; let k: string = \"\"; for (k in r) {}",
            "declare the loop variable here: `for (const key in record)`",
        ),
        (
            "const r: Record<string, number> = {}; for (var k in r) {}",
            "use `const` or `let` here",
        ),
        (
            "const r: Record<string, number> = {}; for (const k: string in r) {}",
            "the loop variable of `for ... in` cannot have a type annotation",
        ),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn tuple_types_have_rules() {
    for (source, message) in [
        (
            "let t: [number, string?] = [1];",
            "an optional item in a tuple is not supported",
        ),
        (
            "let t: [number, ...string[]] = [1];",
            "a `...` item in a tuple is not supported",
        ),
        (
            "let t: [a: number, b: string] = [1, \"a\"];",
            "a named item in a tuple is not supported",
        ),
        ("let t: [number] = [1];", "a tuple has 2 to 4 items"),
        ("let t: [] = [];", "a tuple has 2 to 4 items"),
        (
            "let t: [number, number, number, number, number] = [1, 2, 3, 4, 5];",
            "a tuple has 2 to 4 items",
        ),
        (
            "let t: readonly [number, number] = [1, 2];",
            "`readonly` can only be written before an array type",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}

#[test]
fn type_parameters_have_rules() {
    for (source, message) in [
        (
            "function f<T extends number>(a: T): T { return a; }",
            "a constraint on a type parameter is not supported yet",
        ),
        (
            "function f<T = number>(a: T): T { return a; }",
            "a default for a type parameter is not supported",
        ),
        (
            "export function f<T>(a: T): T { return a; }",
            "a generic function cannot be exported to JavaScript",
        ),
        (
            "function f<T, T>(a: T): T { return a; }",
            "type parameter `T` is declared twice",
        ),
        (
            "interface T { x: i32; } function f<T>(a: T): T { return a; }",
            "type parameter `T` has the name of a type that is already declared",
        ),
        (
            "function f<T>(a: T): T { return a; } function g(): void { const h = f<number>; }",
            "a generic function must be called: `f` has type parameters",
        ),
        (
            "function f<T>(a: T): T { return a; } function g(): void { const h = f; }",
            "a generic function must be called: `f` has type parameters",
        ),
        (
            "function f<T>(a: T, b: T = a): T { return a; }",
            "a generic function cannot have default values yet",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}
