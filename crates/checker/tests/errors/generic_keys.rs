//! A type parameter may key a `Map` or `Set`, if what it becomes can.

use super::errors;
use super::expect_accepted;

#[test]
fn the_type_given_must_be_a_key() {
    let class = "class Counter<K> { m = new Map<K, i32>(); }\n";
    expect_accepted(&format!(
        "{class}function f(): void {{ const a = new Counter<string>(); const b = new Counter<i32>(); }}"
    ));
    let found = errors(
        "function wrap<K>(x: K): Map<K, i32> { return new Map<K, i32>(); }\n\
         function f(): void { wrap(\"a\"); wrap([1]); }",
    );
    assert!(
        found.iter().any(|e| e.message.contains("cannot be made")),
        "{found:?}"
    );
}
