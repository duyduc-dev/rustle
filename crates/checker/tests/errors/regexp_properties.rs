//! The properties of a `RegExp`.

use super::{errors, expect_accepted};

#[test]
fn the_properties_can_be_read() {
    expect_accepted(
        "function f(r: RegExp): string {\n\
           const g: boolean = r.global || r.ignoreCase || r.multiline || r.sticky || r.unicode;\n\
           const n: number = r.lastIndex;\n\
           return r.source + r.flags + g + n;\n\
         }",
    );
}

#[test]
fn what_is_not_there_or_cannot_change() {
    for (body, expected) in [
        (
            "const x = r.exec2;",
            "property `exec2` does not exist on `RegExp`",
        ),
        (
            "r.source = \"a\";",
            "`source` of a `RegExp` cannot be assigned: it can only be read",
        ),
        (
            "r.lastIndex = 0;",
            "`lastIndex` of a `RegExp` cannot be assigned: it can only be read",
        ),
        (
            "const s: number = r.source;",
            "expected `number`, found `string`",
        ),
    ] {
        let found = errors(&format!("function f(r: RegExp): void {{ {body} }}"));
        assert!(
            found.iter().any(|e| e.message.contains(expected)),
            "{body}: {found:?}"
        );
    }
}
