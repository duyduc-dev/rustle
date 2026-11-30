//! `null` and narrowing.

use super::errors;
use super::expect_accepted;
use super::expect_null_error;
use super::nullable_source;

#[test]
fn nullable_values_must_be_checked() {
    expect_null_error("x = a.value;", "`a` may be `null`");
    expect_null_error("a.value = 1;", "`a` may be `null`");
    expect_null_error("c.bump();", "`c` may be `null`");
    expect_null_error("x = list[0];", "`list` may be `null`");
    expect_null_error("list[0] = 1;", "`list` may be `null`");
    expect_null_error("x = s.length;", "`s` may be `null`");
    expect_null_error("for (const v of list) {}", "`list` may be `null`");
    expect_null_error("n += 1;", "`n` may be `null`");
    expect_null_error("x = n;", "expected `number`, found `number | null`");
    expect_null_error(
        "x = n + 1;",
        "operator `+` needs numbers, found `number | null` and `number`",
    );
    expect_null_error(
        "let t: string = `${s}`;",
        "cannot turn `string | null` into text",
    );
    expect_null_error(
        "let t: string = \"a\" + s;",
        "cannot turn `string | null` into text",
    );
    expect_null_error(
        "if (a) {}",
        "a condition must be a `boolean`, found `Node | null`",
    );
}

/// Each of these uses a variable where a check no longer, or never, applies.
#[test]
fn narrowing_never_claims_too_much() {
    let message = "`a` may be `null`";
    let cases = [
        // Only the branch that checked.
        "if (a !== null) {} x = a.value;",
        "if (a === null) { x = a.value; }",
        "if (a !== null) {} else { x = a.value; }",
        // Neither side of `||` is certain.
        "if (a !== null || q) { x = a.value; }",
        "if (!(a !== null && q)) { x = a.value; }",
        "if (a === null && q) { return; } x = a.value;",
        // Assigning may bring `null` back.
        "if (a !== null) { a = b; x = a.value; }",
        "if (a !== null) { a = null; x = a.value; }",
        "if (a !== null) { if (q) { a = maybe(); } x = a.value; }",
        "if (a !== null) { { a = b; } x = a.value; }",
        // A loop may come around again.
        "if (a !== null) { while (q) { x = a.value; a = b; } }",
        "if (a !== null) { for (; q; a = b) { x = a.value; } }",
        "if (a !== null) { for (const v of [1]) { x = a.value; a = null; } }",
        "if (a !== null) { while (q) { a = b; } x = a.value; }",
        // A `break` leaves the loop before the condition fails.
        "while (a === null) { if (q) { break; } a = maybe(); } x = a.value;",
        // Not every branch leaves.
        "if (a === null) { if (q) { return; } } x = a.value;",
        // The update of a `for` follows a body that changed the variable.
        "for (let k: Node | null = a; k !== null; x = k.value) { k = b; }",
    ];
    for body in cases {
        let expected = if body.contains("let k") {
            "`k` may be `null`"
        } else {
            message
        };
        expect_null_error(body, expected);
    }
}

#[test]
fn accepts_what_a_check_proves() {
    let cases = [
        "if (a !== null) { x = a.value; }",
        "if (null !== a) { x = a.value; }",
        "if (a === null) {} else { x = a.value; }",
        "if (a === null) { return; } x = a.value;",
        "if (!(a !== null)) { return; } x = a.value;",
        "if (a === null || b === null) { return; } x = a.value + b.value;",
        "if (a !== null && b !== null) { x = a.value + b.value; }",
        "if (a !== null && a.value > 0) {}",
        "if (a === null || a.value > 0) {}",
        "a = { value: 1, next: null }; x = a.value;",
        "if (a === null) { a = { value: 1, next: null }; } x = a.value;",
        "if (q) { a = { value: 1, next: null }; } else { return; } x = a.value;",
        "while (a !== null) { x += a.value; a = a.next; }",
        "while (a === null) { a = maybe(); } x = a.value;",
        "for (let k: Node | null = a; k !== null; k = k.next) { x += k.value; }",
        "while (true) { if (a === null) { break; } x = a.value; a = a.next; }",
        "while (q) { if (a === null) { continue; } x = a.value; }",
        "if (n !== null) { n += 1; n++; x = n; }",
        "if (s !== null) { s += x; x = s.length; }",
        "if (c !== null) { c.bump(); c.count++; }",
        "if (list !== null) { list[0] = 1; for (const v of list) {} }",
        "x = n ?? 0; x = i ?? 0.5; let t: string = s ?? \"none\"; a = a ?? b; x = n ?? i ?? 1;",
        "n = i; i = null; q = a === b && a !== maybe() && n === x && s === \"x\" && i === 1;",
    ];
    for body in cases {
        expect_accepted(&nullable_source(body));
    }
}

#[test]
fn properties_are_not_narrowed() {
    let found = errors(&nullable_source(
        "if (a !== null && a.next !== null) { x = a.next.value; }",
    ));
    assert_eq!(found[0].message, "`a.next` may be `null`");
    assert_eq!(
        found[0].help.as_deref(),
        Some(
            "only variables are narrowed by a check: copy it into one first, `const next: Node | null = ...;`"
        )
    );
}

#[test]
fn null_where_it_cannot_go() {
    expect_null_error("x = null;", "`number` cannot be `null`");
    expect_null_error("q = x === null;", "a `number` is never `null`");
    expect_null_error(
        "q = null === null;",
        "comparing `null` with `null` is always the same",
    );
    expect_null_error(
        "x = x ?? 1;",
        "the left side of `??` is a `number`, which is never `null`",
    );
    expect_null_error("n = s ?? 1;", "expected `string`, found `number`");
    expect_null_error(
        "q = list === list;",
        "comparing arrays is not supported yet",
    );
    expect_null_error(
        "q = n === s;",
        "cannot compare `number | null` with `string | null`",
    );
    expect_null_error(
        "let t: (i32 | null)[] = [1]; let u: i32[] = t;",
        "expected `i32[]`, found `(i32 | null)[]`",
    );
    let found = errors("export function g(x: i32 | null): void {}");
    assert_eq!(
        found[0].message,
        "exported function `g` cannot take or return an array, an object, a function, a union or `null`"
    );
}
