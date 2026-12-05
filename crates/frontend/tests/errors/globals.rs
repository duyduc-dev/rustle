//! Variables at the top of a file.

#[test]
fn top_level_variables_have_rules() {
    for (source, message) in [
        ("var x: number = 1;", "use `const` or `let`"),
        ("let x: number;", "variable `x` needs an initial value"),
        (
            "let [a]: number[] = [1];",
            "destructuring at the top level needs `const`",
        ),
        (
            "const a: number = 1; const { a } = { a: 2 };",
            "`a` is declared twice",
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
            "export let x: number = 1;",
            "only `const` values can be exported to JavaScript for now",
        ),
        (
            "export const wasm: number = 1;",
            "`wasm` is a reserved name and cannot be exported",
        ),
        (
            "export const x = f();",
            "cannot tell the type of this exported value",
        ),
        (
            "export const { x } = { x: 1 };",
            "a destructuring cannot be exported to JavaScript for now",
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
            "let t: readonly number = 1;",
            "'readonly' type modifier is only permitted on array and tuple literal types.",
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
            "function f<T, U extends T>(a: T): T { return a; }",
            "cannot find type `T`",
        ),
        (
            "function f<T = number>(a: T): T { return a; }",
            "a default for a type parameter is only supported on a class, an interface or a type",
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

#[test]
fn generic_types_have_rules() {
    let box_class = "class Box<T> { value: T; constructor(value: T) { this.value = value; } }";
    for (source, message) in [
        (
            "interface Pair<A = number, B> { first: A; }",
            "a required type parameter cannot follow one with a default",
        ),
        (
            "class Box<T, T> { value: i32 = 1; }",
            "type parameter `T` is declared twice",
        ),
        (
            "interface T { x: i32; } class Box<T> { value: i32 = 1; }",
            "type parameter `T` has the name of a type that is already declared",
        ),
        (
            "class Box<T> { static make(): i32 { return 1; } }",
            "a generic class cannot have `static` members yet",
        ),
        (
            "class A { f<U>(x: U): U { return x; } } class B extends A {}",
            "a method of a class that others extend cannot have type parameters yet",
        ),
        (
            "abstract class A { abstract f<U>(x: U): U; }",
            "an abstract method cannot have type parameters yet",
        ),
        (
            "class A { static f<U>(x: U): U { return x; } } function g(): void { A.f<number>(1); }",
            "`f` is a `static` member: it has no type parameters yet",
        ),
        (
            "class A { f<U>(x: U = 1): U { return x; } }",
            "a generic function cannot have default values yet",
        ),
        (
            "class A { get x<U>(): number { return 1; } }",
            "An accessor cannot have type parameters.",
        ),
        (
            &format!("{box_class} function f(b: Box): void {{}}"),
            "`Box` expects 1 type argument, found 0",
        ),
        (
            &format!("{box_class} function f(b: Box<number, string>): void {{}}"),
            "`Box` expects 1 type argument, found 2",
        ),
        (
            "class P { x: i32 = 1; } function f(b: P<number>): void {}",
            "`P` has no type parameters",
        ),
        (
            "class P { x: i32 = 1; } function f(): void { const b = new P<number>(); }",
            "`P` has no type parameters",
        ),
        (
            &format!(
                "{box_class} class P {{ x: i32 = 1; }} function f(b: Box<number> | P): void {{}}"
            ),
            "class `P` cannot be in a union yet",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}

#[test]
fn implements_has_rules() {
    for (source, message) in [
        (
            "class A implements Missing { x: i32 = 1; }",
            "cannot find type `Missing`",
        ),
        (
            "class B { x: i32 = 1; } class A implements B { x: i32 = 1; }",
            "`B` is a class: `implements` takes an interface",
        ),
        (
            "interface I { x: i32; } class A implements I, I { x: i32 = 1; }",
            "`I` is implemented twice",
        ),
        (
            "interface I { x: i32; } interface J extends Missing { y: i32; }",
            "cannot find type `Missing`",
        ),
        (
            "class C { x: i32 = 1; } interface J extends C { y: i32; }",
            "`C` is a class: an interface can only extend an interface",
        ),
        (
            "interface G<T> { x: T; } interface J extends G { y: i32; }",
            "`G` takes 1 type argument",
        ),
        (
            "interface G<T> { x: T; } interface J extends G<number, string> { y: i32; }",
            "`G` takes 1 type argument",
        ),
        (
            "interface I { x: i32; } interface J extends I<number> { y: i32; }",
            "`I` is not generic",
        ),
        (
            "interface G<T> { x: T; } interface H<T> { x: T; } interface J extends G<number>, H<number> { y: i32; }",
            "interface `J` gets `x` from both `G` and `H`",
        ),
        (
            "interface G<T> { x: T; } interface H<T> extends G<T> {} interface J extends G<string>, H<number> {}",
            "interface `J` gets `x` with two different types",
        ),
        (
            "interface I { x: i32; } interface J extends I, I { y: i32; }",
            "`I` is extended twice",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}

#[test]
fn parents_must_agree() {
    for (source, message) in [
        (
            "interface A { x: number; } interface B extends A { x: string; }",
            "interface `B` extends `A`, but `x` is `number` there and `string` here",
        ),
        (
            "interface A { x: number; } interface B { x: string; } interface C extends A, B { y: number; }",
            "interface `C` gets `x` from both `A` and `B`",
        ),
        (
            "interface A { x: number; } interface B { x: number; } interface C extends A, B { y: number; }",
            "interface `C` gets `x` from both `A` and `B`",
        ),
        (
            "interface A extends B { x: number; } interface B extends A { y: number; }",
            "interface `A` extends itself",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}

#[test]
fn subclasses_have_rules() {
    let base = "class A { x: i32 = 1; constructor(y: i32) { this.x = y; } }";
    for (source, message) in [
        ("class B extends Missing { }", "cannot find type `Missing`"),
        (
            "interface I { x: i32; } class B extends I { x: i32 = 1; }",
            "`I` is an interface: a class `implements` it",
        ),
        (
            "class G<T> { x: i32 = 1; } class B extends G<number> { }",
            "extending a generic class is not supported yet",
        ),
        (
            "class A { x: i32 = 1; } class B<T> extends A { y: T; constructor(y: T) { super(); this.y = y; } }",
            "a generic class cannot extend yet",
        ),
        (
            &format!("{base} class B extends A {{ constructor() {{ this.x = 2; }} }}"),
            "the constructor of a subclass must start with `super(...)`",
        ),
        (
            &format!(
                "{base} class B extends A {{ z: i32 = 1; constructor() {{ super(1); super(2); }} }}"
            ),
            "`super(...)` can only be the first statement of a constructor",
        ),
        (
            &format!("{base} class B extends A {{ f(): void {{ super(1); }} }}"),
            "`super(...)` can only be the first statement of a constructor",
        ),
        (
            "class A { x: number = 1; } class B extends A { x: string = \"\"; }",
            "class `B` incorrectly extends `A`: property `x` is `string`, not `number`",
        ),
        (
            "class A { f(): number { return 1; } } class B extends A { f: number = 1; }",
            "class `B` incorrectly extends `A`: `f` is a method there",
        ),
        (
            "class A { x: i32 = 1; } class B { f(): i32 { return super.x; } }",
            "`super` can only be used in a class that extends another",
        ),
        (
            "class A { x: i32 = 1; } class B extends A { f(): i32 { return super.x; } }",
            "`super.x`: only methods of the base class can be called through `super`",
        ),
        (
            "class A { static n: i32 = 1; } class B extends A { }",
            "a class with `static` members cannot be extended yet",
        ),
        (
            "class A extends B { } class B extends A { }",
            "class `A` extends itself",
        ),
        (
            &format!("{base} class B extends A {{ constructor() {{ super(); }} }}"),
            "`A` expects 1 argument, found 0",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}

#[test]
fn json_has_rules() {
    use super::expect_body_error;
    for (body, message) in [
        (
            "const s: string = JSON.stringify();",
            "`JSON.stringify` takes a value, or a value, `null` and an indent: `JSON.stringify(value, null, 2)`",
        ),
        (
            "const s: string = JSON.stringify(1, null);",
            "`JSON.stringify` takes a value, or a value, `null` and an indent: `JSON.stringify(value, null, 2)`",
        ),
        (
            "const s: string = JSON.stringify(1, [\"a\"], 2);",
            "a replacer is not supported: write `null`",
        ),
        (
            "const s: number = JSON.parse();",
            "`JSON.parse` takes the text: `JSON.parse(text)`",
        ),
        (
            "const s: number = JSON.parse(\"1\", (k: string, v: number): number => v);",
            "a reviver is not supported",
        ),
        ("const s = JSON.other(1);", "`JSON.other` is not supported"),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn regular_expressions_have_rules() {
    use super::expect_body_error;
    for (body, message) in [
        (
            "const r = new RegExp();",
            "`new RegExp` takes a pattern and, optionally, flags: `new RegExp(\"a\", \"g\")`",
        ),
        (
            "const r = new RegExp(\"a\", \"g\", \"i\");",
            "`new RegExp` takes a pattern and, optionally, flags: `new RegExp(\"a\", \"g\")`",
        ),
        (
            "const r = RegExp(\"a\");",
            "`RegExp` is a class: write `new RegExp(...)`",
        ),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn dates_have_rules() {
    use super::expect_body_error;
    for (body, message) in [
        (
            "const d = Date();",
            "`Date` is a class: write `new Date(...)`",
        ),
        (
            "const d = new Date(1, 2, 3, 4, 5, 6, 7, 8);",
            "`new Date` takes nothing, milliseconds, a text, or a year and month with up to five more numbers: `new Date(0)`, `new Date(\"2020-01-31\")`, `new Date(2020, 0, 31)`",
        ),
        (
            "const d = Date.foo(\"2020-01-01\");",
            "`Date.foo` is not supported: `Date` offers `now`, `UTC` and `parse`",
        ),
        ("const d = Date.now(1);", "`Date.now()` takes no arguments"),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn updates_as_values_have_rules() {
    use super::expect_body_error;
    for (body, message) in [
        (
            "const a = [1]; let i = 0; const x = a[i]++;",
            "`++`, `--` and `=` used as a value need a variable, or a field written as `name.field` or `this.field`",
        ),
        (
            "const x = ({ n: 1 }).n++;",
            "`++`, `--` and `=` used as a value need a variable, or a field written as `name.field` or `this.field`",
        ),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn an_interface_may_extend_a_generic_one() {
    for source in [
        "interface G<T> { x: T; } interface J extends G<number> { y: i32; }",
        "interface G<T> { x: T; } interface J<U> extends G<U> { y: U; }",
        "interface G<T> { x: T; } interface H<T> extends G<T> { z: i32; } interface J extends H<string>, G<string> {}",
    ] {
        if let Err(error) = tsrs_frontend::parse("t.ts", source) {
            panic!("{source}: {}", error.message);
        }
    }
}

#[test]
fn a_value_that_cannot_cross_stays_in_the_program() {
    let getters = |source: &str| -> Vec<String> {
        let parsed = tsrs_frontend::parse("t.ts", source).unwrap();
        let mut names: Vec<String> = parsed
            .functions
            .iter()
            .filter(|function| function.name.starts_with("__tsrs_value_"))
            .map(|function| function.name.clone())
            .collect();
        names.sort();
        names
    };
    for source in [
        "interface U { a: number }\nexport const x: U = { a: 1 };",
        "type U = { a: number };\nconst x: U = { a: 1 };\nexport { x };",
        "export const x: number[] = [1];",
        "export const x = { a: 1 };",
        "export const x = [1, 2];",
    ] {
        assert_eq!(getters(source), Vec::<String>::new(), "{source}");
    }
    // The others still cross.
    assert_eq!(
        getters("export const a: number = 1;\nexport const b: number[] = [1];"),
        ["__tsrs_value_a"]
    );
}
