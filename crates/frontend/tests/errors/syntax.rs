//! Syntax that is not supported.

use super::expect_body_error;
use super::expect_error;
use super::message;
use tsrs_frontend::parse;

#[test]
fn requires_annotations() {
    expect_error(
        "function f(n): void {}",
        "t.ts:1:12: error: parameter `n` needs a type annotation",
    );
    expect_error(
        "function f() {}",
        "t.ts:1:1: error: function `f` needs a return type annotation",
    );
    expect_body_error("let x = 1;", "variable `x` needs a type annotation");
    expect_body_error("let x: number;", "variable `x` needs an initial value");
}

#[test]
fn console_can_only_be_called() {
    for (body, message) in [
        ("console.profile(n);", "`console.profile` is not supported"),
        (
            "const c: number = console;",
            "`console` can only be used to call its methods",
        ),
        (
            "const f: number = console.log;",
            "`console` can only be used to call its methods",
        ),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn only_part_of_number_is_supported() {
    for (body, message) in [
        (
            "n = Number.MAX_VALUE;",
            "`Number.MAX_VALUE` is not supported",
        ),
        ("n = Number.isEven(n);", "`Number.isEven` is not supported"),
        (
            "n = Number.EPSILON();",
            "`Number.EPSILON` is a number, not a function",
        ),
        (
            "const f: number = Number.isNaN;",
            "`Number.isNaN` can only be called",
        ),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn only_part_of_math_is_supported() {
    for (body, message) in [
        ("n = Math.cbrt(n);", "`Math.cbrt` is not supported"),
        ("n = Math.LN2;", "`Math.LN2` is not supported"),
        ("n = Math.PI();", "`Math.PI` is a number, not a function"),
        (
            "const f: number = Math.floor;",
            "`Math.floor` can only be called",
        ),
        (
            "const m: number = Math;",
            "`Math` cannot be used as a value",
        ),
        (
            "n = Math.max(...[n]);",
            "spread arguments are not supported",
        ),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn rejects_unsupported_syntax() {
    expect_body_error(
        "n == 1;",
        "only calls and assignments can be used as statements",
    );
    expect_body_error("if (n == 1) {}", "use `===` instead of `==`");
    expect_body_error("if (n != 1) {}", "use `!==` instead of `!=`");
    expect_body_error("n **= 2;", "operator `**=` is not supported");
    expect_body_error("n = n in n;", "operator `in` is not supported yet");
    expect_body_error(
        "let a: number[] = [1]; a[0] |= 1;",
        "`|=` works on a variable or its field only",
    );
    expect_body_error(
        "n.a.b ??= 1;",
        "`??=` works on a variable or its field only",
    );
    expect_body_error(
        "for (; n < 1; n ??= 1) {}",
        "`??=` cannot be written in the update of a `for`",
    );
    expect_body_error(
        "n = n?.length;",
        "`?.` cannot be used here, since it may give `undefined`",
    );
    expect_body_error(
        "n = n++;",
        "assignments, `++` and `--` can only be used as statements",
    );
    expect_body_error("a: while (true) {}", "labels are not supported");
    expect_body_error(
        "function g(): void {}",
        "nested functions are not supported yet",
    );
    expect_error(
        "if (true) {}",
        "t.ts:1:1: error: only functions, interfaces, classes and variables are allowed at the top level",
    );
    expect_error(
        "async function f(): void {}",
        "t.ts:1:1: error: async functions are not supported yet",
    );
}

#[test]
fn rejects_unsupported_string_syntax() {
    expect_body_error("n = tag`x`;", "tagged templates are not supported");
}

#[test]
fn rejects_unsupported_array_syntax() {
    expect_body_error(
        "let a: number[] = [1, , 2];",
        "empty slots are not supported in arrays",
    );
    expect_body_error("let a: readonly number[] = [];", "unsupported type");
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
fn rejects_unsupported_null_syntax() {
    expect_body_error(
        "n = n?.length;",
        "`?.` cannot be used here, since it may give `undefined`",
    );
}

#[test]
fn rejects_unsupported_closure_syntax() {
    expect_body_error(
        "let g: () => void = () => {};",
        "this arrow function needs a return type annotation",
    );
    expect_body_error(
        "let g: (x: number) => void = (x): void => {};",
        "parameter `x` needs a type annotation",
    );
    expect_body_error(
        "let g: () => void = function (): void {};",
        "`function` expressions are not supported: use an arrow function",
    );
    expect_body_error(
        "let g: () => void = async (): Promise<void> => {};",
        "async functions are not supported yet",
    );
    expect_body_error(
        "let g: () => void = (): void => { g(); };",
        "`g` is used before its declaration",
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
    let subject = "`switch` is only supported on a variable, or the `kind` of one";
    expect_body_error("switch (a.b) { default: break; }", subject);
    expect_body_error("switch (n + 1) { default: break; }", subject);
    expect_body_error("switch (a.b.kind) { default: break; }", subject);
    expect_body_error("switch (n.kind) {}", "this `switch` has no cases");
    expect_body_error(
        "switch (n.kind) { case 1: break; }",
        "each `case` must be a string",
    );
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
fn optional_chains_have_places() {
    let nowhere = "`?.` cannot be used here, since it may give `undefined`";
    for (body, message) in [
        ("console.log(a?.b);", nowhere),
        ("const t: string = `${a?.b}`;", nowhere),
        ("if (a?.b) {}", nowhere),
        ("n = -a?.b;", nowhere),
        ("f(a?.b);", nowhere),
        (
            "n?.toString?.();",
            "optional calls `?.()` are not supported",
        ),
    ] {
        expect_body_error(&format!("let a: number | null = 1; {body}"), message);
    }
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
            "const [x]: number[] = a;",
            "only objects can be destructured here",
        ),
        (
            "const { x } = a;",
            "a destructuring needs a type annotation, as in `const { a }: T = value`",
        ),
        (
            "const { ...rest }: number = n;",
            "`...` is not supported in a destructuring",
        ),
        (
            "let p: number = 1; const { x = 1 }: number = p;",
            "defaults and nested patterns are not supported in a destructuring",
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
            "function f(a = 1): void {}",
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

#[test]
fn built_in_calls_with_types() {
    for (body, expected) in [
        (
            "Array.isArray(n);",
            "of `Array`, only `Array.from(items)` is supported",
        ),
        (
            "Array.from(n, n);",
            "of `Array`, only `Array.from(items)` is supported",
        ),
        (
            "document.querySelector<number>(\"p\");",
            "only `HTMLElement` and `HTMLInputElement` can be asked for",
        ),
        (
            "n.toString<number>();",
            "generic calls are not supported yet",
        ),
    ] {
        expect_body_error(body, expected);
    }
}

#[test]
fn only_new_errors_can_be_thrown() {
    let only = "only a new `Error` can be thrown";
    for (body, expected) in [
        ("throw \"text\";", only),
        ("throw n;", only),
        ("throw new Map<i32, i32>();", only),
        ("throw Error(\"x\");", only),
        (
            "throw new Error(\"x\", { cause: n });",
            "`new Error(...)` takes only a message",
        ),
        (
            "try { n = 1; } catch {}",
            "`try` is not supported: a thrown error stops the program",
        ),
    ] {
        expect_body_error(body, expected);
    }
    // A class of the file may be called `Error`.
    assert_eq!(
        message("class Error {} function f(): void { throw new Error(); }"),
        only
    );
}

#[test]
fn undefined_has_its_places() {
    let held = "`undefined` cannot be held in a collection yet";
    for (source, expected) in [
        (
            "function f(a: i32 | null | undefined): void {}",
            "a type cannot be both `| null` and `| undefined` yet",
        ),
        ("function f(a: (i32 | undefined)[]): void {}", held),
        ("function f(a: Map<string, i32 | undefined>): void {}", held),
        ("function f(a: Set<i32 | undefined>): void {}", held),
        (
            "interface A { x: i32 | undefined; }",
            "write `x?: T` for a property that may be `undefined`",
        ),
        (
            "interface A { x?: i32 | null; }",
            "`?` together with `| null` is not supported yet",
        ),
        (
            "function f(a?: i32 | null): void {}",
            "`?` together with `| null` is not supported yet",
        ),
    ] {
        assert_eq!(message(source), expected, "{source}");
    }
}

/// A chain may hold nothing but an optional call, deep down.
#[test]
fn optional_calls_are_reported_wherever_they_stand() {
    let message = "optional calls `?.()` are not supported";
    for body in [
        "n = a.f?.().c ?? 0;",
        "n = a.f?.()[0] ?? 0;",
        "n = a?.() ?? 0;",
        "n = a.b.f?.().c.d ?? 0;",
    ] {
        expect_body_error(&format!("let a: number = 1; {body}"), message);
    }
}
