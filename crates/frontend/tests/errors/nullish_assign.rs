//! `??=` on a slot reads it twice, so the slot must be plain.

use super::message;

#[test]
fn the_slot_must_be_plain() {
    let source = "function f(r: Record<string, i32>, k: string): void { r[k.trim()] ??= 1; }";
    assert_eq!(
        message(source),
        "`??=` works on a variable or its field only"
    );
}
