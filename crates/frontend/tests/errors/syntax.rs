//! Syntax that is not supported.

use super::expect_body_error;
use super::expect_error;
use tsrs_frontend::parse;

#[test]
fn requires_annotations() {
    expect_error(
        "function f(n): void {}",
        "t.ts:1:12: error: parameter `n` needs a type annotation",
    );
    expect_error(
        "function f() { return 1; }",
        "t.ts:1:1: error: function `f` needs a return type annotation",
    );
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
            "n = Number.MAX_INTEGER;",
            "`Number.MAX_INTEGER` is not supported",
        ),
        ("n = Number.isEven(n);", "`Number.isEven` is not supported"),
        (
            "n = Number.EPSILON();",
            "`Number.EPSILON` is a number, not a function",
        ),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn only_part_of_math_is_supported() {
    for (body, message) in [
        ("n = Math.asinh(n);", "`Math.asinh` is not supported"),
        (
            "const k = Object.freeze(n);",
            "`Object.freeze` takes an object or a list written out",
        ),
        (
            "const k = Object.hasOwn({});",
            "`Object.hasOwn` takes two arguments: the record and the key",
        ),
        (
            "const w: WeakRef<string> | null = null;",
            "a `WeakRef` holds an object or an element",
        ),
        (
            "const w = new WeakRef();",
            "`new WeakRef` takes one argument: what to point to",
        ),
        (
            "const w: WeakRef | null = null;",
            "`WeakRef` needs to say what it points to, as in `WeakRef<Item>`",
        ),
        (
            "const k = Object.keys();",
            "`Object.keys` takes one argument",
        ),
        (
            "const r: Record<boolean, i32> = {};",
            "the key of a `Record` must be `string`, `number`, an enum or a union of texts",
        ),
        (
            "const r: Record<string> = {};",
            "`Record` needs its key and value types, as in `Record<string, i32>`",
        ),
        ("n = Math.MAX_VALUE;", "`Math.MAX_VALUE` is not supported"),
        ("n = Math.PI();", "`Math.PI` is a number, not a function"),
        (
            "const m: number = Math;",
            "`Math` cannot be used as a value",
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
    // Only against `null` or `undefined` does `==` mean something JS-specific.
    expect_body_error("if (n == 1 + 1) {}", "use `===` instead of `==`");
    expect_body_error(
        "n = delete n;",
        "`delete` can only be used as a statement, as in `delete record[key];`",
    );
    expect_body_error(
        "delete n;",
        "`delete` takes a key of a record: `delete record[key];`",
    );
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
        "a: { }",
        "only a loop can have a label: write `a: for (...)`",
    );
    expect_body_error(
        "function g<T>(): void {}",
        "a generic function inside a function is not supported yet",
    );
    expect_error(
        "debugger;",
        "t.ts:1:1: error: only imports, declarations and plain statements (calls, `if`, loops, `try`) are allowed at the top level",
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
fn statements_may_stand_at_the_top_level() {
    for source in [
        "const x = 5;\nconsole.log(x);",
        "let n = 0;\nfor (let i = 0; i < 3; i++) { n += i; }\nif (n > 1) { n = 0; } else { n = 1; }",
        "const names: string[] = [];\nnames.push(\"a\");\ntry { throw new Error(\"x\"); } catch (e) { names.push(\"b\"); }",
        "function f(): void {}\nf();\nwhile (false) {}\nlabel: for (;;) { break label; }",
    ] {
        if let Err(error) = parse("t.ts", source) {
            panic!("{source}: {}", error.message);
        }
    }
    // oxc refuses a `return` outside a function itself.
    expect_error(
        "return;",
        "t.ts:1:1: error: A 'return' statement can only be used within a function body.",
    );
}

#[test]
fn a_function_that_returns_no_value_is_void() {
    // As in TS: no `return value` anywhere in it (not counting inner functions).
    for source in [
        "function hello() { console.log(\"hi\"); }\nhello();",
        "function f() {}",
        "function f(n: number) { if (n > 1) { return; } }",
        "function f() { const g = (): number => { return 1; }; g(); }",
        "class A { run() { console.log(1); } }",
    ] {
        if let Err(error) = parse("t.ts", source) {
            panic!("{source}: {}", error.message);
        }
    }
    // A value is returned, so the type must be written.
    expect_error(
        "function f() { if (true) { return 1; } }",
        "t.ts:1:1: error: function `f` needs a return type annotation",
    );
}
