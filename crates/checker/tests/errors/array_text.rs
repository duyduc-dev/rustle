//! An array as text.

use super::errors;
use super::expect_accepted;

#[test]
fn an_array_of_plain_items_is_text() {
    expect_accepted(
        "function f(a: number[], s: string[]): string {\n\
           return a.toString() + `${s}` + String(a) + (\"x\" + s);\n\
         }",
    );
}

#[test]
fn other_arrays_and_arguments_are_rejected() {
    for (body, expected) in [
        (
            "const a: number[][] = [[1]]; const s = String(a);",
            "`toString` does not work on items of type `number[]`",
        ),
        (
            "const a: number[] = [1]; const s = a.toString(\",\");",
            "`toString` expects 0 arguments",
        ),
    ] {
        let found = errors(&format!("function f(): void {{ {body} }}"));
        assert!(
            found.iter().any(|e| e.message.contains(expected)),
            "{body}: {found:?}"
        );
    }
}
