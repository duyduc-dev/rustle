//! `set.values()` and `set.keys()` are for looping.

use super::errors;
use super::expect_accepted;

#[test]
fn set_views_are_accepted_where_they_are_walked() {
    expect_accepted(
        "function f(s: Set<i32>): i32 { let t: i32 = 0; for (const v of s.values()) { t += v; } \
         const a: i32[] = [...s.keys()]; return t + Array.from(s.values()).length + a.length; }",
    );
    let found = errors("function f(s: Set<i32>): void { const v = s.values(); }");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.contains("`values` is not supported"),
        "{found:?}"
    );
}
