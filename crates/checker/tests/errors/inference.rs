//! Variables that write no type.

use super::errors;
use super::expect_accepted;

/// The messages for `body`, in a function that has a `string` and an `i32`.
fn messages(body: &str) -> Vec<String> {
    let source = format!(
        "function take(n: i32): void {{}}\nfunction mode(m: \"on\" | \"off\"): void {{}}\n\
         function f(s: string, i: i32): void {{ {body} }}"
    );
    errors(&source).into_iter().map(|e| e.message).collect()
}

#[test]
fn a_variable_takes_the_type_of_its_value() {
    for body in [
        "const a = 1; let b = a; b = 2.5; const c: number = b;",
        "let n = s.length; n = 0.5; n += i;",
        "const parts = s.split(\",\"); const first: string = parts[0];",
        "const sizes = [i, 2.5]; sizes.push(0.5);",
        "const kept: i32[] = [i]; const copy = [...kept]; take(copy[0]);",
        "const on = \"on\"; mode(on); const copy = on; mode(copy);",
        "const either = i > 0 ? \"on\" : \"off\"; mode(either);",
        "const on = \"on\"; let text = on; text = s; const t: string = text;",
        "let text = \"on\"; text = s;",
        "const double = (n: number): number => n * 2; const d: number = double(i);",
        "const seen = new Map<string, i32>(); seen.set(s, i); const found = seen.get(s);\n\
         const sure: number = found ?? 0;",
        "for (let k = 0; k < s.length; k++) { const c = s[k]; }",
    ] {
        assert_eq!(messages(body), Vec::<String>::new(), "{body}");
    }
    expect_accepted("const LIMIT = 3; function f(): number { return LIMIT * 2; }");
    expect_accepted(
        "const ON = \"on\"; function g(m: \"on\" | \"off\"): void {} function f(): void { g(ON); }",
    );
}

#[test]
fn whole_numbers_are_never_i32_unless_written() {
    for declared in [
        "let n = 0;",
        "const n = s.length;",
        "let n = i;",
        "const n = i + 1;",
    ] {
        assert_eq!(
            messages(&format!("{declared} take(n);")),
            ["expected `i32`, found `number`"],
            "{declared}"
        );
    }
    let help = errors("function t(n: i32): void {} function f(): void { let k = 0; t(k); }");
    assert!(
        help[0]
            .help
            .as_deref()
            .unwrap()
            .starts_with("`k` writes no type"),
        "{help:?}"
    );
}

#[test]
fn some_values_do_not_say_their_type() {
    for (body, message) in [
        (
            "let x = null; x = take(1);",
            "cannot tell the type of the variable from this value",
        ),
        (
            "let x = undefined; x = take(1);",
            "cannot tell the type of the variable from this value",
        ),
        (
            "const x = [];",
            "cannot tell the element type of an empty array",
        ),
        (
            "const x = { a: [] };",
            "cannot tell the element type of an empty array",
        ),
        ("let x = 1; x = s;", "expected `number`, found `string`"),
        (
            "const on = \"on\"; let t = on; mode(t);",
            "expected `\"off\" | \"on\"`, found `string`",
        ),
    ] {
        assert_eq!(messages(body), [message], "{body}");
    }
}

#[test]
fn a_variable_with_a_wrong_value_is_reported_once() {
    let body = "let x = null; x += 2; const y: number = x; take(x); x.go();";
    assert_eq!(
        messages(body),
        ["cannot tell the type of the variable from this value"],
        "{body}"
    );
    let globals = "let g = null; function f(): number { g = 2; g += 1; return g; }";
    assert_eq!(errors(globals).len(), 1, "{:?}", errors(globals));
}

#[test]
fn a_variable_that_starts_empty_takes_the_type_assigned_later() {
    // As in TS, from what is assigned in the same scope.
    for body in [
        "let x = null; x = 1; const y: number | null = x;",
        "let x = undefined; x = \"a\"; const y: string | undefined = x;",
        "let x = null; if (true) { x = 2 * 3; } const y: number | null = x;",
        "let x = null; x = i > 1; const y: boolean | null = x;",
        "let x = null; x = 1; x = \"a\"; const y: number | string | null = x;",
        "let x = undefined; x = true; x = 2; x = 3; const y: number | boolean | undefined = x;",
        // `null` and `undefined` both assigned.
        "let x = null; x = 1; x = undefined; const y: number | null | undefined = x;",
        "let x = undefined; x = null; x = \"a\"; const y: string | null | undefined = x;",
        "let x = null; x = \"a\" + s; const y: string | null = x;",
    ] {
        assert_eq!(messages(body), Vec::<String>::new(), "{body}");
    }
    // The type found is the one the variable has.
    assert_eq!(
        messages("let x = null; x = 1; const y: string | null = x;"),
        ["expected `string`, found `number | null`"]
    );
}

#[test]
fn a_variable_that_starts_empty_still_needs_a_type_when_unclear() {
    for body in [
        // Assigned only by a function (`tsc` reports that too).
        "let x = null; const f = (): void => { x = 1; };",
        // A value whose type is not told by its shape.
        "let x = null; x = take(1);",
    ] {
        assert_eq!(
            messages(body),
            ["cannot tell the type of the variable from this value"],
            "{body}"
        );
    }
}

#[test]
fn a_variable_that_is_only_ever_null_is_accepted() {
    // As in TS: nothing is assigned, so it stays empty.
    for body in [
        "let x = null;",
        "let x = undefined; const same = x === undefined;",
        "let x = null; if (x === null) { take(1); }",
    ] {
        assert_eq!(messages(body), Vec::<String>::new(), "{body}");
    }
    // What `tsc` says of a `const` that is null.
    assert_eq!(
        messages("const x = null; const f = (): number => x.size + x;"),
        ["`x` may be `null`"]
    );
}
