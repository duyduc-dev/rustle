//! Values used as conditions.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "interface P {{ id: i32; next: P | null; flag: boolean | null; }}\n\
         function f(n: number, i: i32, s: string, p: P | null, q: P, u: number | string, \
         v: i32 | null, w: string | undefined, a: i32[] | null, b: boolean): void {{ {body} }}"
    )
}

fn messages(body: &str) -> Vec<String> {
    errors(&source(body))
        .into_iter()
        .map(|error| error.message)
        .collect()
}

#[test]
fn any_value_can_be_a_condition() {
    expect_accepted(&source(
        "if (n) {} while (i) {} for (; s; ) {} if (p && p.next && !q.flag) {} if (q) {} \
         b = !n; b = !p; b = !!s; b = Boolean(v); const t: i32 = w ? 1 : 2; console.assert(a); \
         if (a || n && s) {} if (p?.next) {} if (p?.flag) {}",
    ));
}

#[test]
fn a_true_condition_narrows() {
    expect_accepted(&source(
        "if (p) { i = p.id; } if (!p) { return; } i = p.id; if (v) { i = v; } \
         if (w && w.length > 0) { s = w; } if (!a || a.length === 0) { return; } i = a[0]; \
         const x: i32 = q.next ? 1 : 0;",
    ));
    expect_accepted(&source("if (a) {} else { const none: i32[] | null = a; }"));
}

#[test]
fn a_false_condition_does_not_prove_null() {
    // `0` and `""` are false too, so what is left may still be a value.
    for body in [
        "if (v) {} else { i = v; }",
        "if (!w) { s = w; }",
        "if (p) {} else { i = p.id; }",
        "if (v) {} i = v;",
        "if (p || v) { i = p.id; }",
    ] {
        assert!(!messages(body).is_empty(), "{body}");
    }
}

#[test]
fn some_things_still_have_rules() {
    assert_eq!(
        messages("if (u) {}"),
        ["a condition cannot be a `number | string`"]
    );
    // Outside a condition, `&&` and `||` give one of their sides in JS.
    assert_eq!(messages("const x = s || \"none\";").len(), 1);
}
