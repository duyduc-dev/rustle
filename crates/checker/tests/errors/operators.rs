//! `? :`, `Math` and `**`.

use super::{expect_accepted, expect_error};

#[test]
fn conditionals_check_their_parts() {
    expect_error(
        "n = n ? 1 : 2;",
        "a condition must be a `boolean`, found `number`",
    );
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
