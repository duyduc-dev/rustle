//! `switch` on a property that is not the tag of a union.

use super::{errors, expect_accepted};

fn source(body: &str) -> String {
    format!(
        "interface T {{ status: \"a\" | \"b\"; kind: \"x\" | \"y\"; n: i32; }} \
         function f(t: T, s: string): i32 {{ {body} return 0; }}"
    )
}

#[test]
fn a_plain_property_may_be_switched_on() {
    expect_accepted(&source(
        "switch (t.status) { case \"a\": return 1; case \"b\": return 2; } \
         switch (t.kind) { case \"x\": return 1; default: return 2; } \
         switch (t.n) { case 1: return 1; } switch (t.n + 1) { default: return 3; }",
    ));
}

#[test]
fn the_cases_must_fit_the_property() {
    let found = |body: &str| -> Vec<String> {
        errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect()
    };
    assert_eq!(found("switch (t.kind) { case \"z\": return 1; }").len(), 1);
    assert_eq!(found("switch (t.status) { case 1: return 1; }").len(), 1);
    assert_eq!(found("switch (t.n) { case \"a\": return 1; }").len(), 1);
}
