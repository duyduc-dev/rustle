//! Rules for labels: they name loops, and a jump must find one.

use super::message;

#[test]
fn labels_have_rules() {
    for (body, expected) in [
        (
            "for (let i = 0; i < 2; i++) { break nope; }",
            "there is no loop labeled `nope` here",
        ),
        (
            "a: for (;;) { a: for (;;) { break a; } }",
            "the label `a` is already used by a loop around this one",
        ),
        (
            "a: { break a; }",
            "only a loop can have a label: write `a: for (...)`",
        ),
        (
            "a: for (let i = 0; i < 2; i++) { try { break a; } catch (e) { } }",
            "`break` cannot leave a `try` body yet",
        ),
        (
            "a: for (let i = 0; i < 2; i++) { } for (;;) { break a; }",
            "there is no loop labeled `a` here",
        ),
        (
            "a: for (let i = 0; i < 2; i++) { const g = () => { break a; }; }",
            "there is no loop labeled `a` here",
        ),
    ] {
        let source = format!("function f(): void {{ {body} }}");
        assert_eq!(message(&source), expected, "body: {body}");
    }
}
