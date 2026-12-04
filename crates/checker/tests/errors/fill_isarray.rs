//! `fill` on any array, and `Array.isArray`.

use super::errors;
use super::expect_accepted;

#[test]
fn fill_needs_the_item_type_and_a_changeable_array() {
    let found = errors("function f(a: string[]): void { a.fill(1); }");
    assert_eq!(found.len(), 1);
    let found = errors("function f(a: readonly number[]): void { a.fill(1); }");
    assert_eq!(found.len(), 1, "{found:?}");
    let found = errors("function f(a: number[]): void { a.fill(); }");
    assert_eq!(found.len(), 1);
}

#[test]
fn is_array_follows_the_type() {
    expect_accepted(
        "function f(a: number[], n: number): boolean { return Array.isArray(a) && !Array.isArray(n); }",
    );
    let found = errors("function f(a: number[] | null): boolean { return Array.isArray(a); }");
    assert_eq!(found.len(), 1);
}
