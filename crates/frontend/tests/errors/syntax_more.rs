//! Syntax that is not supported (more).

use super::expect_body_error;
use super::message;
use tsrs_frontend::parse;

#[test]
fn rejects_unsupported_array_syntax() {
    expect_body_error(
        "let a: number[] = [1, , 2];",
        "empty slots are not supported in arrays",
    );
    expect_body_error(
        "let a: ReadonlyArray<number, string> = [];",
        "unsupported type",
    );
    expect_body_error(
        "for (n of [1]) {}",
        "declare the loop variable here: `for (const item of items)`",
    );
    expect_body_error(
        "for (const a of a) {}",
        "`a` is used before its declaration",
    );
    expect_body_error(
        "for (const x of [1]) { x = 2; }",
        "cannot assign to `x` because it is a constant",
    );
}

#[test]
fn rejects_unsupported_closure_syntax() {
    expect_body_error(
        "let g: () => void = function (): void {};",
        "`function` expressions are not supported: use an arrow function",
    );
    expect_body_error(
        "let g: () => void = async (): Promise<void> => {};",
        "async functions are not supported yet",
    );
    expect_body_error(
        "let g: () => void = (): void => { h(); }; let h: () => void = (): void => {};",
        "`h` is used before its declaration",
    );
    expect_body_error(
        "const g = (x: number): asserts x is number => {};",
        "`asserts x is T` functions are not supported",
    );
    expect_body_error(
        "while (true) { let g: () => void = (): void => { break; }; }",
        "`break` is only allowed inside a loop",
    );
    expect_body_error(
        "for (let i: number = 0; i < n; n = [1].reduce((a: number, b: number): number => a, 0)) {}",
        "an arrow function cannot be written in the update of a `for`",
    );
}

#[test]
fn rejects_unsupported_switch_syntax() {
    let subject =
        "`switch` is only supported on a variable, or the `kind` (or `type`, `tag`, ...) of one";
    expect_body_error("switch (a.b) { default: break; }", subject);
    expect_body_error("switch (n + 1) { default: break; }", subject);
    expect_body_error("switch (a.b.kind) { default: break; }", subject);
    expect_body_error("switch (n.kind) {}", "this `switch` has no cases");
    for case in ["n", "n + 1", "-n", "true", "null", "`a`"] {
        expect_body_error(
            &format!("switch (n) {{ case {case}: break; }}"),
            "each `case` must be a string or a number, written out",
        );
    }
    expect_body_error(
        "switch (n.kind) { default: return; case \"a\": return; }",
        "`default` must come last",
    );
    expect_body_error(
        "switch (n.kind) { case \"a\": continue; }",
        "`continue` is only allowed inside a loop",
    );
    expect_body_error(
        "switch (n.kind) { case \"a\": const f: () => void = (): void => { break; }; }",
        "`break` is only allowed inside a loop",
    );
}

#[test]
fn maps_and_sets_say_what_they_hold() {
    for (body, message) in [
        (
            "let m: Map = new Map();",
            "`Map` needs to say what it holds, as in `Map<string, i32>`",
        ),
        (
            "let s: Set<string, i32> = new Set();",
            "`Set` needs to say what it holds, as in `Set<string>`",
        ),
        (
            "let m: Map<number[], i32> = new Map();",
            "a key of a `Map` must be a string, a number, a boolean or an object",
        ),
        (
            "let s: Set<string | null> = new Set();",
            "a member of a `Set` must be a string, a number, a boolean or an object",
        ),
        (
            "const m: Map<string> = new Map<string>();",
            "`Map` needs to say what it holds, as in `Map<string, i32>`",
        ),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn only_some_destructuring_is_supported() {
    for (body, message) in [
        (
            "const [[x] = []]: number[][] = [];",
            "nested patterns are not supported in a destructuring",
        ),
        (
            "const { ...rest }: number = n;",
            "`...rest` is not supported in an object pattern",
        ),
        (
            "const { x: { y } = n }: number = n;",
            "nested patterns are not supported in a destructuring",
        ),
        (
            "for (const [a] of n) {}",
            "a map gives pairs: write `for (const [key, value] of map)`",
        ),
        (
            "for (const [a, , b] of n) {}",
            "this pattern is not supported",
        ),
    ] {
        match tsrs_frontend::parse("t.ts", &format!("function f(n: number): void {{ {body} }}")) {
            Ok(_) => panic!("expected an error for: {body}"),
            Err(error) => assert_eq!(error.message, message, "{body}"),
        }
    }
}

#[test]
fn default_values_have_places() {
    let alone = "a default value is worked out on its own: it cannot use parameters or `this`";
    for source in [
        "function f(a: i32, b: i32 = a): void {}",
        "function f(a: i32 = b, b: i32 = 1): void {}",
        "class C { x: i32 = 1; m(y: i32 = this.x): void {} }",
        // The parameter hides the variable of the same name, as in TS.
        "const n: i32 = 1; function f(n: i32, m: i32 = n): void {}",
    ] {
        let error = parse("t.ts", source).expect_err(source);
        assert_eq!(error.help.as_deref(), Some(alone), "{source}: {error}");
    }
    for (source, expected) in [
        (
            "function f(a: i32 = 1, b: i32): void {}",
            "a parameter without a default value cannot follow one with it",
        ),
        (
            "function f(): void { const g: () => void = (a?: i32): void => {}; }",
            "`?` parameters are only supported on functions, methods and constructors",
        ),
        (
            "function f(a = [1]): void {}",
            "a parameter with a default value needs a type annotation",
        ),
        (
            "function f(): void { const g: () => void = (a: i32 = 1): void => {}; }",
            "default values are only supported on functions, methods and constructors",
        ),
    ] {
        assert_eq!(message(source), expected, "{source}");
    }
}
