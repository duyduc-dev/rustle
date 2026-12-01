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
}

#[test]
fn exports_pass_simple_values_that_may_be_empty() {
    expect_accepted(
        "type Mode = \"on\" | \"off\";
         export function a(x: i32 | null, y: number | undefined): boolean | null { return null; }
         export function b(s?: string, m: Mode | null = \"on\"): Mode | undefined { return undefined; }
         export function c(t: string | null): string | null { return t; }",
    );
    for signature in [
        "(x: number | string | null): void {}",
        "(x: number[] | null): void {}",
        "(): number[] | undefined { return undefined; }",
        "(p?: P): void {}",
        "(): P | null { return null; }",
        "(f: (() => void) | null): void {}",
    ] {
        let found = errors(&format!(
            "interface P {{ x: i32; }}\nexport function g{signature}"
        ));
        assert_eq!(
            found[0].message,
            "exported function `g` cannot take or return an object, a function, a union, or an array of anything but numbers, booleans and strings",
            "{signature}"
        );
    }
}

#[test]
fn top_level_variables_are_checked() {
    let source = |body: &str| {
        format!(
            "interface Item {{ id: i32; }}\n\
             const fixed: Item | null = null;\n\
             let held: Item | null = null;\n\
             let total: i32 = 0;\n\
             function f(n: number, s: string): void {{ {body} }}"
        )
    };
    for (body, message) in [
        ("n = held.id;", "`held` may be `null`"),
        (
            "if (held !== null) { n = held.id; }",
            "`held` may be `null`",
        ),
        ("n = fixed.id;", "`fixed` may be `null`"),
        ("total = n;", "expected `i32`, found `number`"),
        (
            "total /= 2;",
            "`/=` produces a `number`, which cannot be stored in the `i32` variable `total`",
        ),
        ("held += 1;", "`held` is a `Item | null`"),
        ("total = s;", "expected `i32`, found `string`"),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        if body.starts_with("total /=") {
            assert_eq!(found.len(), 1, "{body}: {found:?}");
        } else {
            assert_eq!(found, [message], "{body}");
        }
    }
    expect_accepted(&source(
        "if (fixed !== null) { n = fixed.id; } const copy: Item | null = held; if (copy !== null) { n = copy.id; } \
         held = { id: 1 }; held = null; total += 1; total++; n = (held ?? fixed ?? { id: 2 }).id; \
         const later: () => void = (): void => { if (fixed !== null) { total = fixed.id; } }; later();",
    ));
    expect_error_in(
        "const wrong: number = \"a\";",
        "expected `number`, found `string`",
    );
}

fn expect_error_in(source: &str, message: &str) {
    let found: Vec<String> = errors(source).into_iter().map(|e| e.message).collect();
    assert_eq!(found, [message], "{source}");
}

#[test]
fn optional_chains_are_checked() {
    let source = |body: &str| {
        format!(
            "interface Item {{ id: i32; name: string | null; list: i32[]; }}\n\
             function f(item: Item | null, sure: Item, items: Item[], n: number, m: string | null): void {{ {body} }}"
        )
    };
    for (body, message) in [
        (
            "n = sure?.id ?? 0;",
            "`sure` is never `null`: write `.` instead of `?.`",
        ),
        (
            "if (item?.name === null) {}",
            "this may be `null` or `undefined`, which tsrs cannot tell apart",
        ),
        (
            "if (item?.name !== m) {}",
            "one side may be `null` or `undefined`, so the other must be neither",
        ),
        ("n = item?.id ?? \"a\";", "expected `i32`, found `string`"),
        (
            "if (item?.id === 1) { n = item.id; }",
            "`item` may be `null`",
        ),
        (
            "n = item?.missing ?? 0;",
            "property `missing` does not exist on `Item`",
        ),
        (
            "n = items.find((i: Item): boolean => true).id ?? 0;",
            "this value may be `undefined`",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
    expect_accepted(&source(
        "n = item?.id ?? 0; const t: string = item?.name ?? \"-\"; const u: string | null = item?.name ?? null; \
         item?.list.push(1); n = item?.list.length ?? 0; n = item?.list[0] ?? 0; \
         if (item?.id === 1 || item?.name !== \"x\") {} n = items.find((i: Item): boolean => true)?.id ?? 0; \
         n = items.at(0)?.id ?? item?.id ?? 3; if (item?.id === item?.id) {}",
    ));
}

#[test]
fn an_optional_call_needs_what_may_be_missing() {
    let source = |body: &str| {
        format!(
            "interface W {{ on?: (v: i32) => void; get: () => i32; }} \
             function f(w: W, g: (() => i32) | null, h: () => void, n: i32 | null): void {{ {body} }}"
        )
    };
    expect_accepted(&source(
        "g?.(); w.on?.(1); const a: i32 = g?.() ?? 0; const b: i32 | null = g?.() ?? null;",
    ));
    for body in [
        "h?.();",
        "w.get?.();",
        "n?.();",
        "w.on?.(\"a\");",
        "w.on(1);",
    ] {
        assert_eq!(errors(&source(body)).len(), 1, "{body}");
    }
}
