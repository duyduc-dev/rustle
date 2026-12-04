//! `toLocaleString` on a number takes a locale text.

use super::errors;
use super::expect_accepted;

#[test]
fn the_locale_is_text() {
    expect_accepted(
        "function f(n: number, i: i32): string { return n.toLocaleString() + i.toLocaleString(\"de-DE\"); }",
    );
    let found = errors("function f(n: number): string { return n.toLocaleString(1); }");
    assert_eq!(found.len(), 1);
    let found = errors("function f(n: number): string { return n.toLocaleString(\"a\", \"b\"); }");
    assert_eq!(found.len(), 1);
    let found = errors("function f(b: boolean): string { return b.toLocaleString(); }");
    assert_eq!(found.len(), 1);
}
