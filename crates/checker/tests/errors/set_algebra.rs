//! `Set` methods that take another set.

use super::{errors, expect_accepted};

#[test]
fn two_sets_can_be_combined() {
    expect_accepted(
        "function f(a: Set<number>, b: Set<number>): boolean {\n\
           const u: Set<number> = a.union(b).intersection(a).difference(b).symmetricDifference(a);\n\
           return u.isSubsetOf(a) || a.isSupersetOf(b) || a.isDisjointFrom(b);\n\
         }",
    );
}

#[test]
fn the_other_set_must_be_of_the_same_kind() {
    for (body, expected) in [
        ("a.union(s);", "expected `Set<i32>`, found `Set<string>`"),
        ("a.union([1]);", "expected `Set<i32>`, found `number[]`"),
        (
            "const x: boolean = a.union(a);",
            "expected `boolean`, found `Set<i32>`",
        ),
        ("a.union();", "`union` expects 1 argument, found 0"),
    ] {
        let found = errors(&format!(
            "function f(a: Set<i32>, s: Set<string>): void {{ {body} }}"
        ));
        assert!(
            found.iter().any(|e| e.message.contains(expected)),
            "{body}: {found:?}"
        );
    }
}
