//! `.keys().next().value` is the first key, and nothing else of an iterator is.

use super::errors;
use super::expect_accepted;

#[test]
fn only_the_first_value_is_supported() {
    expect_accepted(
        "function f(m: Map<string, i32>): string { return m.keys().next().value ?? \"\"; }",
    );
    let found = errors("function f(m: Map<string, i32>): void { const it = m.keys().next(); }");
    assert!(!found.is_empty());
}
