//! `? :`, `Math` and `**`.

use super::{expect_accepted, expect_error};

#[test]
fn conditionals_check_their_parts() {
    expect_error("n = b ? 1 : true;", "expected `number`, found `boolean`");
    expect_error("i = b ? i : n;", "expected `i32`, found `number`");
    expect_error(
        "const s: string = `${b ? n : \"x\"}`;",
        "the two sides of `? :` have different types, `number` and `string`",
    );
    expect_error(
        "const s: string = `${b ? null : null}`;",
        "both sides of `? :` are `null`",
    );
}

#[test]
fn math_checks_its_values() {
    expect_error("n = Math.floor(b);", "expected `number`, found `boolean`");
    expect_error("n = Math.max(n, b);", "expected `number`, found `boolean`");
    expect_error(
        "n = Math.pow(n);",
        "`Math.pow` expects 2 arguments, found 1",
    );
    expect_error(
        "n = Math.random(n);",
        "`Math.random` expects 0 arguments, found 1",
    );
    expect_error(
        "n = Math.abs(...[n]);",
        "`...` can only be used in an array, an object, `push`, `unshift` and the rest \
         parameter of a function",
    );
    expect_error(
        "n = Math.max(...[b]);",
        "`...` in `Math.max` needs a list of numbers",
    );
    expect_error(
        "n = Math.max(...[n], \"x\");",
        "expected `number`, found `string`",
    );
    expect_error("n = Math.min();", "`Math.min` needs at least 1 argument");
    expect_error("n = b ** 2;", "expected `number`, found `boolean`");
    // These give a `number`, even for `i32` values.
    for body in ["i = Math.floor(i);", "i = i ** 2;", "i = Math.max(i, n);"] {
        expect_error(body, "expected `i32`, found `number`");
    }
}

#[test]
fn console_log_prints_any_value() {
    expect_error(
        "log(); console.log(log());",
        "`log` does not return a value",
    );
    expect_error(
        "const x: number = console.log(n);",
        "`console.log` does not return a value",
    );
    expect_accepted(
        "interface Item { value: i32; }\n\
         class Box2 { act: () => void = (): void => {}; list: Item[] = []; }\n\
         function f(e: HTMLElement, m: Item | null, u: number | string): void {\n\
           console.log();\n\
           console.log(e, m, u, null, new Box2(), [1, 2], (): void => {});\n\
           return console.log(f);\n\
         }",
    );
}

#[test]
fn console_methods_check_their_arguments() {
    for (body, message) in [
        (
            "console.assert();",
            "`console.assert` expects at least 1 argument, found 0",
        ),
        (
            "console.table();",
            "`console.table` expects 1 to 2 arguments, found 0",
        ),
        (
            "console.table(n, \"a\");",
            "expected `readonly string[]`, found `string`",
        ),
        (
            "console.dir(n, n);",
            "`console.dir` expects 1 argument, found 2",
        ),
        ("console.time(n);", "expected `string`, found `number`"),
        (
            "console.count(\"a\", \"b\");",
            "`console.count` expects 0 to 1 arguments, found 2",
        ),
        (
            "console.groupEnd(n);",
            "`console.groupEnd` expects 0 arguments, found 1",
        ),
        (
            "n = console.warn(n);",
            "`console.warn` does not return a value",
        ),
    ] {
        expect_error(body, message);
    }
    expect_accepted(
        "function f(a: number[], s: string, n: number | null): void {\n\
           console.log(); console.error(a, null); console.warn(s); console.info(n);\n\
           console.debug(1, true); console.trace(); console.trace(s, a); console.dir(a);\n\
           console.dirxml(a, s); console.table(a); console.table(a, [\"x\"]); console.table(a, []);\n\
           console.group(); console.group(s, n); console.groupCollapsed(s); console.groupEnd();\n\
           console.time(); console.time(s); console.timeLog(); console.timeLog(s, a, null);\n\
           console.timeEnd(s); console.count(); console.count(s); console.countReset(s);\n\
           console.assert(n !== null); console.assert(a.length > 0, s, a, null); console.clear();\n\
         }",
    );
}

#[test]
fn numbers_and_text_are_checked() {
    for (body, message) in [
        ("n = Number();", "`Number` expects 1 argument, found 0"),
        ("n = Number([n]);", "`Number` cannot convert `number[]`"),
        ("n = parseInt(n);", "expected `string`, found `number`"),
        (
            "n = parseFloat(\"1\", 10);",
            "`parseFloat` expects 1 argument, found 2",
        ),
        (
            "n = parseInt(\"1\", \"2\");",
            "expected `number`, found `string`",
        ),
        ("b = isNaN(\"1\");", "expected `number`, found `string`"),
        ("n = n.toFixed(2);", "expected `number`, found `string`"),
        (
            "const t: string = n.toFixed(1, 2);",
            "`toFixed` expects 0 to 1 arguments, found 2",
        ),
        (
            "const t: string = n.toString(16, 2);",
            "`toString` expects 0 to 1 arguments, found 2",
        ),
        (
            "const t: string = n.toString(\"x\");",
            "expected `number`, found `string`",
        ),
        (
            "const t: string = b.toString(16);",
            "`toString` expects 0 arguments, found 1",
        ),
        (
            "const t: string = n.toPrecision(1, 2);",
            "`toPrecision` expects 0 to 1 arguments, found 2",
        ),
        (
            "const t: string = n.toExponential(\"x\");",
            "expected `number`, found `string`",
        ),
        (
            "const t: string = n.valueOf();",
            "method `valueOf` is not supported on `number`",
        ),
        (
            "const t: string = b.toFixed(2);",
            "method `toFixed` is not supported on `boolean`",
        ),
    ] {
        expect_error(body, message);
    }
    expect_accepted(
        "function parseInt2(parseInt: number): number { return parseInt; }\n\
         function f(s: string, n: number, i: i32, b: boolean, u: number | string): void {\n\
           n = Number(s) + Number(b) + Number(i) + Number(n) + parseInt(s) + parseInt(s, i) + parseFloat(s) + Number.parseInt(s, 2);\n\
           b = isNaN(n) || isFinite(i) || Number.isInteger(n) || Number.isSafeInteger(i);\n\
           n = Number.MAX_SAFE_INTEGER + Number.MIN_SAFE_INTEGER + Number.EPSILON;\n\
           s = n.toFixed(i) + i.toFixed() + n.toString() + b.toString() + (n + 1).toFixed(1);\n\
           if (typeof u === \"number\") { s = u.toFixed(2); }\n\
         }",
    );
}

#[test]
fn bitwise_operators_need_numbers() {
    for (body, message) in [
        (
            "n = b | n;",
            "operator `|` needs numbers, found `boolean` and `number`",
        ),
        (
            "n = n << b;",
            "operator `<<` needs numbers, found `number` and `boolean`",
        ),
        ("n = ~b;", "operator `~` needs a number, found `boolean`"),
        ("i = i >>> 1;", "expected `i32`, found `number`"),
        ("b = n & 1;", "expected `boolean`, found `i32`"),
        (
            "b ||= n === 1; b &&= n;",
            "operator `&&` needs `boolean` operands, found `boolean` and `number`",
        ),
        ("n ??= 1;", "a `number` is never `null` or `undefined`"),
    ] {
        expect_error(body, message);
    }
    expect_accepted(
        "function f(n: number, i: i32, b: boolean, m: string | null): void {\n\
           i = n | 0; i = n & i; i ^= 5; i <<= i; n = i >>> 1; n >>>= 2; i = ~n; b ||= b; b &&= !b; m ??= \"x\";\n\
           do { i--; } while (i > 0 && (i & 1) === 0);\n\
         }",
    );
}

#[test]
fn conditionals_and_math_are_accepted() {
    expect_accepted(
        "interface Item { value: i32; }\n\
         function f(item: Item | null, i: i32, n: number, b: boolean): void {\n\
           const read: i32 = item !== null ? item.value : 0;\n\
           const other: i32 = item === null ? 0 : item.value;\n\
           const kept: Item | null = b ? item : null;\n\
           const mixed: number = (b ? i : n) + (b ? 1 : i);\n\
           const union: number | string = b ? n : \"x\";\n\
           const low: i32 = Math.min(i, 3, Math.abs(read));\n\
           const whole: i32 = Math.max(1, 2);\n\
           const real: number = Math.max(i, n) + Math.sqrt(i) + i ** 2 + Math.PI;\n\
           const list: i32[] = b ? [low] : [];\n\
           Math.random();\n\
         }",
    );
}
