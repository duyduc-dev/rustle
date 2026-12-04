//! `with` and `toSpliced` copy the array.

use super::errors;
use super::expect_accepted;

#[test]
fn copies_of_arrays() {
    expect_accepted(
        "function f(a: readonly i32[]): i32[] { const b: i32[] = a.with(0, 1); return b.toSpliced(0, 1, 5, 6); }",
    );
    for (call, expected) in [
        ("a.with(0, \"x\")", "expected `i32`"),
        ("a.with(0)", "`with` expects 2 arguments"),
        ("a.toSpliced(0, 1, \"x\")", "expected `i32`"),
        ("a.toSpliced()", "`toSpliced` expects at least 1 argument"),
    ] {
        let found = errors(&format!("function f(a: i32[]): void {{ {call}; }}"));
        assert!(!found.is_empty(), "{call}");
        assert!(
            found.iter().any(|e| e.message.contains(expected)),
            "{call}: {found:?}"
        );
    }
}
