//! Syntax that is not supported.

use super::expect_body_error;
use super::expect_error;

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
        ("n = Math.clz32(n);", "`Math.clz32` is not supported"),
        (
            "const k = Object.fromEntries({});",
            "`Object.fromEntries` is not supported",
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
            "const f: number = Math.floor;",
            "`Math.floor` can only be called",
        ),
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
        "t.ts:1:1: error: only imports, functions, interfaces, classes and variables are allowed at the top level",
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
