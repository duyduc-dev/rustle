//! A generic class whose key type cannot be a key.

use super::message;

#[test]
fn a_copy_with_a_bad_key_is_refused() {
    let source = "class Counter<K> { m = new Map<K, i32>(); }\n\
                  function f(): void { const a = new Counter<i32[]>(); }";
    assert_eq!(
        message(source),
        "`Counter<i32[]>` cannot be made: a key of a `Map` or a member of a `Set` must be a \
         string, a number, a boolean or an object"
    );
}
