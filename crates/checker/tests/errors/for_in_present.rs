//! `r[k]` inside `for (const k in r)`.

use super::{errors, expect_accepted};

fn source(body: &str) -> String {
    format!(
        "function f(r: Record<string, number>, o: Record<string, number>): number {{ \
         let s = 0; {body} return s; }}"
    )
}

#[test]
fn the_key_of_the_loop_is_there() {
    expect_accepted(&source("for (const k in r) { s += r[k]; }"));
    expect_accepted(&source(
        "for (const k in r) { const v: number = r[k]; s += v; }",
    ));
}

#[test]
fn only_that_record_and_that_key() {
    let wanted = "expected `number`, found `number | undefined`";
    for body in [
        "for (const k in r) { s += o[k]; }",
        "for (const k in r) { s += r[k + \"x\"]; }",
        "for (const k in r) { s += r[\"a\"]; }",
        "for (const k in r) { r = o; s += r[k]; }",
        "for (let k in r) { k = \"z\"; s += r[k]; }",
        "for (const k in r) { } s += r[\"k\"];",
    ] {
        let found = errors(&source(body));
        assert!(
            found.iter().any(|e| e.message.contains(wanted)),
            "{body}: {found:?}"
        );
    }
}
