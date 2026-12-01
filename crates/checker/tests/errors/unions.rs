//! Unions of numbers, strings and booleans.

use super::errors;
use super::expect_accepted;
use super::union_source;

#[test]
fn unions_must_be_narrowed_before_use() {
    let cases = [
        ("n = u;", "expected `number`, found `number | string`"),
        (
            "n = u + 1;",
            "operator `+` needs numbers, found `number | string` and `number`",
        ),
        ("s = s + u;", "cannot turn `number | string` into text"),
        ("s += u;", "cannot turn `number | string` into text"),
        (
            "n = u.length;",
            "property `length` does not exist on `number | string`",
        ),
        (
            "s = u.slice(1);",
            "method `slice` is not supported on `number | string`",
        ),
        ("s = u[0];", "`number | string` cannot be indexed"),
        (
            "if (u) {}",
            "a condition must be a `boolean`, found `number | string`",
        ),
        (
            "if (u === 1) {}",
            "cannot compare `number | string` with `number`",
        ),
        (
            "if (u === u) {}",
            "cannot compare `number | string` with `number | string`",
        ),
        ("u += 1;", "`u` is a `number | string` here"),
        ("u++;", "`u` is a `number | string` here"),
        (
            "p.v += 1;",
            "field `v` is a `number | string`, so it can only be assigned with `=`",
        ),
        (
            "if (typeof p.v === \"string\") { s = p.v; }",
            "expected `string`, found `number | string`",
        ),
        (
            "s = `${w}`;",
            "cannot turn `number | string | null` into text",
        ),
        (
            "if (typeof w !== \"boolean\") {}",
            "`w` is never a `boolean`",
        ),
        (
            "if (typeof n === \"number\") {}",
            "`n` is always a `number`",
        ),
        ("if (typeof n === \"string\") {}", "`n` is never a `string`"),
        ("u = true;", "expected `number | string`, found `boolean`"),
        ("u = null;", "`number | string` cannot be `null`"),
        (
            "u = v;",
            "expected `number | string`, found `number | string | boolean`",
        ),
        (
            "u = w;",
            "expected `number | string`, found `number | string | null`",
        ),
        ("x = n;", "expected `i32 | string`, found `number`"),
        ("x = 1.5;", "expected `i32 | string`, found `number`"),
        (
            "s = `${w ?? true}`;",
            "expected `number | string`, found `boolean`",
        ),
        // Only one branch checked, so nothing is known afterwards.
        (
            "if (typeof u === \"string\") {} s = u;",
            "expected `string`, found `number | string`",
        ),
        // A loop may come around after the assignment.
        (
            "u = s; while (n < 3) { s = u; u = 1; }",
            "expected `string`, found `number | string`",
        ),
        (
            "if (typeof u === \"string\" || n > 0) { s = u; }",
            "expected `string`, found `number | string`",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&union_source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
}

#[test]
fn unions_are_narrowed() {
    expect_accepted(&union_source(
        "if (typeof u === \"string\") { s = u; n = u.length; } else { n = u; }",
    ));
    expect_accepted(&union_source(
        "if (typeof u !== \"number\") { return; } n = u * 2; u += 1; u++;",
    ));
    // Assigning narrows too.
    expect_accepted(&union_source("u = s; n = u.length; u = n; n = u + 1;"));
    expect_accepted(&union_source(
        "if (typeof v !== \"boolean\") { u = v; if (typeof v === \"number\") { n = v; } }",
    ));
    expect_accepted(&union_source(
        "if (w === null) { return; } u = w; if (typeof w === \"string\") { s = w; } else { n = w; }",
    ));
    expect_accepted(&union_source(
        "if (typeof u === \"string\" && u.length > 1) { s = u; } \
         if (typeof u !== \"string\" || u.length > 1) {} else { s = u; }",
    ));
    expect_accepted(&union_source(
        "while (typeof u !== \"string\") { u = `${u}`; } s = u;",
    ));
    // Into bigger unions, and in templates.
    expect_accepted(&union_source(
        "v = u; w = u; w = x; u = x; v = n; w = null; s = `${u} ${v} ${w ?? x}`;",
    ));
    expect_accepted(&union_source(
        "u = w ?? s; v = w ?? false; const k: number | string = n; w = u; x = 3; x = -4;",
    ));
}

#[test]
fn exports_cannot_pass_unions() {
    let found = errors("export function g(u: number | string): void {}");
    assert_eq!(
        found[0].message,
        "exported function `g` cannot take or return an object, a function, a union, or an array of anything but numbers, booleans and strings"
    );
}
