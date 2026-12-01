//! `switch` on a number.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "function f(n: number, i: i32, s: string, m: i32 | null, b: boolean, a: i32[]): void {{ {body} }}"
    )
}

#[test]
fn a_switch_on_a_number_is_checked() {
    for (body, message) in [
        (
            "switch (i) { case 1.5: break; }",
            "`i` is an `i32`, so it is never 1.5",
        ),
        (
            "switch (i) { case 2147483648: break; }",
            "`i` is an `i32`, so it is never 2147483648",
        ),
        (
            "switch (n) { case 1: break; case 1.0: break; }",
            "1 has a `case` already",
        ),
        (
            "switch (n) { case 0: break; case -0: break; }",
            "-0 has a `case` already",
        ),
        (
            "switch (i) { case 2: case 2: break; }",
            "2 has a `case` already",
        ),
        (
            "switch (s) { case 1: break; }",
            "`s` is a string: this `case` is not",
        ),
        ("switch (m) { case 1: break; }", "`m` may be `null`"),
        (
            "switch (b) { case 1: break; }",
            "`switch` needs a string or a number, found `boolean`",
        ),
        (
            "switch (a) { case 1: break; }",
            "`switch` needs a string or a number, found `i32[]`",
        ),
        (
            "switch (i) { case 1: i = 2; case 2: break; }",
            "this `case` runs into the next one",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
    expect_accepted(&source(
        "if (m !== null) { switch (m) { case 1: break; case -5: return; default: } } \
         for (let k = 0; k < 3; k++) { switch (k) { case 0: continue; case 1: break; } }",
    ));
}

#[test]
fn only_a_default_makes_one_always_match() {
    let with = "function f(n: i32): i32 { switch (n) { case 1: return 1; default: return 2; } }";
    expect_accepted(with);
    let without = "function f(n: i32): i32 { switch (n) { case 1: return 1; case 2: return 2; } }";
    assert_eq!(errors(without).len(), 1);
}
