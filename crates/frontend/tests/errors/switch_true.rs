//! `switch (true)`.

use super::expect_body_error;
use tsrs_frontend::parse;

#[test]
fn what_a_switch_true_must_look_like() {
    for (body, message) in [
        (
            "switch (true) { case n > 1: n = 1; case n > 2: return; }",
            "each `case` of a `switch` must end with `break`, `return`, `continue` or `throw`",
        ),
        (
            "switch (true) { case n > 1: case n > 2: return; }",
            "cases that share a body are not supported in `switch (true)`: join the conditions with `||`",
        ),
        (
            "switch (true) { default: return; case n > 1: return; }",
            "`default` must come last",
        ),
        (
            "switch (true) { case n > 1: if (n > 5) { break; } n = 2; break; }",
            "`break` can only end a `case` of `switch (true)`",
        ),
        ("switch (true) { }", "this `switch` has no cases"),
    ] {
        expect_body_error(body, message);
    }
}

#[test]
fn a_switch_true_is_accepted() {
    for body in [
        "switch (true) { case n > 1: return; default: n = 1; }",
        "switch (true) { case n > 1: n = 2; break; case n < 0: { n = 3; break; } }",
        "for (;;) { switch (true) { case n > 1: continue; default: break; } break; }",
    ] {
        let source = format!("function f(n: number): void {{\n{body}\n}}");
        assert!(parse("t.ts", &source).is_ok(), "{body}");
    }
}
