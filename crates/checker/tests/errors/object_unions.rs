//! Unions of objects, and `switch`.

use super::errors;
use super::expect_accepted;
use super::tagged_source;

#[test]
fn object_unions_are_checked() {
    let cases = [
        ("n = a.r;", "property `r` does not exist on `C | S | T`"),
        ("n = a.id;", "property `id` does not exist on `C | S | T`"),
        ("a.both = 1;", "`both` of a `C | S | T` cannot be assigned"),
        ("a.kind = \"c\";", "`kind` cannot be changed"),
        ("c.kind = \"c\";", "`kind` cannot be changed"),
        ("if (a.kind === \"x\") {}", "`a.kind` is never \"x\""),
        ("c = a;", "expected `C`, found `C | S | T`"),
        (
            "if (a === b) {}",
            "cannot compare `C | S | T` with `C | S | T`",
        ),
        (
            "if (a) {}",
            "a condition must be a `boolean`, found `C | S | T`",
        ),
        ("word = `${a}`;", "cannot turn `C | S | T` into text"),
        ("if (m.kind === \"c\") {}", "`m` may be `null`"),
        (
            "a = { r: 1, id: 2, both: 3 };",
            "this object needs a `kind` to say which of `C | S | T` it is",
        ),
        (
            "a = { kind: word, r: 1, id: 2, both: 3 };",
            "the `kind` here must be written as \"c\" or \"s\" or \"t\"",
        ),
        (
            "c = { r: 1, id: 2, both: 3 };",
            "this `C` is missing `kind`",
        ),
        (
            "c = { kind: \"s\", r: 1, id: 2, both: 3 };",
            "the `kind` of a `C` is always \"c\"",
        ),
        (
            "switch (c.kind) { case \"c\": break; }",
            "`c` is always a `C`, so there is nothing to `switch` on",
        ),
        (
            "switch (m.kind) { case \"c\": break; }",
            "`m` may be `null`",
        ),
        (
            "switch (a.kind) { case \"z\": break; }",
            "`a.kind` is never \"z\"",
        ),
        (
            "switch (a.kind) { case \"c\": break; case \"c\": break; }",
            "\"c\" has a `case` already",
        ),
        (
            "switch (a.kind) { case \"c\": n = 1; case \"s\": break; }",
            "this `case` runs into the next one",
        ),
        (
            "switch (a.kind) { case \"c\": n = a.side; break; }",
            "property `side` does not exist on `C`",
        ),
        // A case that breaks out proves nothing about what follows.
        (
            "switch (a.kind) { case \"c\": break; case \"s\": return; } const r: S | T = a;",
            "expected `S | T`, found `C | S | T`",
        ),
        // Nor does one that assigns the variable.
        (
            "switch (a.kind) { case \"c\": a = b; return; } const r: S | T = a;",
            "expected `S | T`, found `C | S | T`",
        ),
        (
            "if (a.kind === \"c\") {} c = a;",
            "expected `C`, found `C | S | T`",
        ),
        (
            "if (a.kind === \"c\" || n > 0) { c = a; }",
            "expected `C`, found `C | S | T`",
        ),
        (
            "a = c; while (n < 3) { c = a; a = b; }",
            "expected `C`, found `C | S | T`",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&tagged_source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
}

#[test]
fn object_unions_are_narrowed() {
    expect_accepted(&tagged_source(
        "if (a.kind === \"c\") { n = a.r + a.id; c = a; } else { const rest: S | T = a; }",
    ));
    expect_accepted(&tagged_source(
        "if (a.kind !== \"s\") { return; } word = a.id; n = a.side;",
    ));
    expect_accepted(&tagged_source(
        "if (a.kind === \"c\" || a.kind === \"t\") { const x: C | T = a; } \
         k = a.both; word = a.kind;",
    ));
    expect_accepted(&tagged_source("a = c; n = a.r; a = b; k = a.both;"));
    expect_accepted(&tagged_source(
        "if (m !== null && m.kind === \"c\" && m.r > 0) { c = m; } a = m ?? c;",
    ));
    expect_accepted(&tagged_source(
        "switch (a.kind) { case \"c\": n = a.r; break; case \"s\": case \"t\": { const x: S | T = a; } }",
    ));
    expect_accepted(&tagged_source(
        "switch (a.kind) { case \"c\": return; case \"s\": return; } n = a.base;",
    ));
    expect_accepted(&tagged_source(
        "switch (a.kind) { case \"c\": break; default: const x: S | T = a; }",
    ));
}

#[test]
fn a_switch_must_cover_every_kind_to_return_always() {
    let types = "interface C { kind: \"c\"; } interface S { kind: \"s\"; } type Sh = C | S;";
    expect_accepted(&format!(
        "{types} function f(a: Sh): number {{ switch (a.kind) {{ case \"c\": return 1; \
         case \"s\": return 2; }} }}"
    ));
    expect_accepted(&format!(
        "{types} function f(a: Sh): number {{ switch (a.kind) {{ case \"c\": return 1; \
         default: return 2; }} }}"
    ));
    let found = errors(&format!(
        "{types} function f(a: Sh): number {{ switch (a.kind) {{ case \"c\": return 1; }} }}"
    ));
    assert_eq!(
        found[0].message,
        "function `f` does not return a value on every path"
    );
    assert_eq!(
        found[0].help.as_deref(),
        Some("the `switch` has no `case` for \"s\": add it, or a `return` after the `switch`")
    );
    // A `break` leaves the `switch` without returning.
    let found = errors(&format!(
        "{types} function f(a: Sh, b: boolean): number {{ switch (a.kind) {{ \
         case \"c\": if (b) {{ break; }} return 1; case \"s\": return 2; }} }}"
    ));
    assert_eq!(found.len(), 1);
}
