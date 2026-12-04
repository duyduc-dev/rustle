//! An object is text only if it declares `toString(): string`.

use super::errors;
use super::expect_accepted;

#[test]
fn only_a_text_to_string_counts() {
    for (class, expected) in [
        ("class A { x: i32 = 1; }", "cannot turn `A` into text"),
        (
            "class A { toString(): i32 { return 1; } }",
            "cannot turn `A` into text",
        ),
        (
            "class A { toString(base: i32): string { return \"a\"; } }",
            "cannot turn `A` into text",
        ),
    ] {
        let source = format!("{class}\nfunction f(a: A): string {{ return `${{a}}`; }}");
        let found = errors(&source);
        assert_eq!(found.len(), 1, "{class}");
        assert_eq!(found[0].message, expected, "{class}");
    }
}

#[test]
fn a_text_to_string_is_accepted() {
    expect_accepted(
        "class A { toString(): string { return \"a\"; } }\n\
         function f(a: A): string { return \"x\" + a + `${a}` + String(a); }",
    );
}
