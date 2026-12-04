//! `reduce` without a first value starts from an item.

use super::errors;
use super::expect_accepted;

#[test]
fn the_total_is_an_item() {
    expect_accepted(
        "function f(a: number[], s: string[]): number { return a.reduce((x, y) => x + y) + s.reduceRight((x, y) => x + y).length; }",
    );
    // The result must be an item, as the total is one.
    let found = errors("function f(a: number[]): number { return a.reduce((x, y) => x > y); }");
    assert_eq!(found.len(), 1, "{found:?}");
    let found = errors("function f(a: number[]): number { return a.reduce(); }");
    assert_eq!(found.len(), 1);
}
