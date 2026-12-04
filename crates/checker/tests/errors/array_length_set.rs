//! `list.length = n`.

use super::errors;
use super::expect_accepted;

#[test]
fn a_list_may_be_cut_short() {
    expect_accepted(
        "function f(a: number[], n: number): void {\n\
           a.length = 0;\n\
           a.length = n;\n\
         }",
    );
}

#[test]
fn what_cannot_be_done_to_a_length() {
    for (body, expected) in [
        (
            "const a: readonly number[] = [1]; a.length = 0;",
            "the length of a `readonly` array cannot be changed",
        ),
        (
            "const a: number[] = [1]; a.length += 1;",
            "only `list.length = n` is supported, not `+=` and the like",
        ),
        (
            "const a: number[] = [1]; a.length = \"0\";",
            "expected `number`, found `string`",
        ),
        (
            "const s: string = \"a\"; s.length = 0;",
            "`length` of a `string` cannot be assigned",
        ),
    ] {
        let found = errors(&format!("function f(): void {{ {body} }}"));
        assert!(
            found.iter().any(|e| e.message.contains(expected)),
            "{body}: {found:?}"
        );
    }
}
