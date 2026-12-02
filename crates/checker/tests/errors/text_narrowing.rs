//! A `string` that a check has shown to be one of some texts fits a union of texts.

use super::errors;
use super::expect_accepted;

const HEAD: &str = "type S = \"a\" | \"b\" | \"c\";\n";

fn messages(body: &str) -> Vec<String> {
    let source = format!("{HEAD}{body}");
    errors(&source).into_iter().map(|e| e.message).collect()
}

#[test]
fn checks_that_name_the_texts_narrow_a_string() {
    for body in [
        // `||` of equalities, and an early return.
        "function f(t: string): S { if (t === \"a\" || t === \"b\") { return t; } throw new Error(\"x\"); }",
        // `else` of a `!==`.
        "function f(t: string): S { if (t !== \"a\") { throw new Error(\"x\"); } return t; }",
        // Several `!==` joined by `&&`, as the way to give up.
        "function f(t: string): S { if (t !== \"a\" && t !== \"c\") { throw new Error(\"x\"); } return t; }",
        // A `switch` with several texts for one body.
        "function f(t: string): S { switch (t) { case \"a\": case \"b\": return t; default: throw new Error(\"x\"); } }",
        // One text.
        "function f(t: string): S { switch (t) { case \"c\": return t; default: throw new Error(\"x\"); } }",
        // The narrowed value is still a string.
        "function f(t: string): number { if (t === \"a\") { return t.length; } return 0; }",
    ] {
        expect_accepted(&format!("{HEAD}{body}"));
    }
}

#[test]
fn what_is_not_proven_is_still_a_string() {
    let found = "expected `\"a\" | \"b\" | \"c\"`, found `string`";
    for body in [
        // Only some of the ways out are checked.
        "function f(t: string): S { if (t === \"a\") { return \"a\"; } return t; }",
        // `!==` says what it is not, not what it is.
        "function f(t: string): S { if (t !== \"a\") { return t; } return \"a\"; }",
        // An assignment forgets what was known.
        "function f(t: string): S { let u: string = t; if (u === \"a\") { u = \"zz\"; return u; } return \"a\"; }",
    ] {
        assert_eq!(messages(body), [found], "{body}");
    }
}

#[test]
fn a_text_that_is_not_in_the_union_is_reported() {
    assert_eq!(
        messages(
            "function f(t: string): S { if (t === \"a\" || t === \"z\") { return t; } throw new Error(\"x\"); }"
        ),
        ["expected `\"a\" | \"b\" | \"c\"`, found `\"a\" | \"z\"`"]
    );
}
