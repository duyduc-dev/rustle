//! `??=` on a slot of a record, and as a value.

use super::expect_accepted;

#[test]
fn nullish_assign_gives_the_value() {
    expect_accepted(
        "function f(r: Record<string, i32[]>, k: string, w: string[]): i32 {\n\
         (r[k] ??= []).push(1); r[w[0]] ??= []; const a = (r[k] ??= [2]); return a.length; }",
    );
}
