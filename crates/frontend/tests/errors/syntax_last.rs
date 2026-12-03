//! Syntax that is not supported (last).

use super::expect_body_error;
use super::message;

#[test]
fn built_in_calls_with_types() {
    for (body, expected) in [
        (
            "Array.isArray(n);",
            "of `Array`, only `Array.from(items)` and `Array.from({ length: n }, (_, i) => ...)` are \
             supported",
        ),
        (
            "Array.from(n, n);",
            "of `Array`, only `Array.from(items)` and `Array.from({ length: n }, (_, i) => ...)` are \
             supported",
        ),
        (
            "Array.from({ length: n }, (x, i) => i);",
            "the first parameter of the callback is always `undefined`: write `_`",
        ),
        (
            "Array.from({ length: n, more: n }, (_, i) => i);",
            "write `{ length: n }` and nothing else",
        ),
        (
            "String.fromCodePoint(n);",
            "`String.fromCodePoint` is not supported",
        ),
        (
            "Array.from({ length: n }, n);",
            "the second argument must be an arrow function",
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
fn errors_are_new_errors() {
    for (body, expected) in [
        (
            "throw new Error(\"x\", { cause: n });",
            "`new Error(...)` takes only a message",
        ),
        (
            "while (n > 0) { try { n = 1; } finally { break; } }",
            "`break` cannot leave a `try` body yet",
        ),
        (
            "while (n > 0) { try { n = 1; } catch { continue; } finally { n = 2; } }",
            "`continue` cannot leave a `try` body yet",
        ),
        ("try { n = 1; }", "Missing catch or finally clause"),
        (
            "while (n > 0) { try { break; } catch {} }",
            "`break` cannot leave a `try` body yet",
        ),
        (
            "while (n > 0) { try { n = 1; continue; } catch {} }",
            "`continue` cannot leave a `try` body yet",
        ),
        (
            "try { n = 1; } catch ({ message }) { n = 2; }",
            "the error that `catch` names must be a plain name",
        ),
        (
            "try { n = 1; } catch (e) { const x = e instanceof Map; }",
            "`instanceof` only works with a class of the program, `Error`, `RangeError` or `TypeError`",
        ),
    ] {
        expect_body_error(body, expected);
    }
    assert_eq!(
        message("interface I { x: i32 } function f(n: i32): void { const x = n instanceof I; }"),
        "`I` is an interface: `instanceof` needs a class"
    );
    // The names of the errors are taken.
    assert_eq!(
        message("class Error {} function f(): void { }"),
        "`Error` is a reserved type name"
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

#[test]
fn rest_parameters_have_rules() {
    for (source, expected) in [
        (
            "function f(...a: i32[]): void {} export function g(...a: i32[]): void {}",
            "an exported function cannot have a rest parameter yet",
        ),
        (
            "function f(a: i32 = 1, ...b: i32[]): void {}",
            "a rest parameter cannot follow parameters with default values yet",
        ),
        (
            "function f(...b: i32): void {}",
            "rest parameter `b` must be an array, as in `...b: i32[]`",
        ),
        (
            "function f(...b): void {}",
            "parameter `b` needs a type annotation",
        ),
        (
            "function f(...[a]: i32[]): void {}",
            "a rest parameter must be a plain name",
        ),
        (
            "function f(): void { const g: (...a: i32[]) => void = (...a: i32[]): void => {}; }",
            "rest parameters are not supported",
        ),
        (
            "const g: (...a: i32[]) => void = null;",
            "rest parameters are not supported",
        ),
    ] {
        assert_eq!(message(source), expected, "{source}");
    }
}
