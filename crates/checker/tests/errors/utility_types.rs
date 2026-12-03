//! `Partial`, `Required`, `Readonly`, `Pick` and `Omit`.

use super::{errors, expect_accepted};

const BASE: &str = "interface U { id: i32; name: string; admin?: boolean }\n\
                    class C { x: i32 = 0; }\n";

fn messages(body: &str) -> Vec<String> {
    let source = format!("{BASE}function f(): void {{ {body} }}");
    errors(&source).into_iter().map(|e| e.message).collect()
}

#[test]
fn utility_types_are_accepted() {
    expect_accepted(&format!(
        "{BASE}function f(a: Partial<U>, b: Required<U>, c: Readonly<U>, d: Pick<U, \"id\">, \
         e: Omit<U, \"id\" | \"name\">): i32 {{ return (a.id ?? 0) + b.id + c.id + d.id \
         + (e.admin === undefined ? 0 : 1); }}"
    ));
}

#[test]
fn utility_types_are_checked() {
    for (body, message) in [
        (
            "const p: Partial<U> = { id: \"x\" };",
            "expected `i32`, found `string`",
        ),
        (
            "const p: Pick<U, \"id\"> = { id: 1, name: \"n\" };",
            "`Pick<U, \"id\">` has no property `name`",
        ),
        (
            "const p: Omit<U, \"name\"> = { id: 1 }; const n = p.name;",
            "property `name` does not exist on `Omit<U, \"name\">`",
        ),
        (
            "const p: Readonly<U> = { id: 1, name: \"n\" }; p.id = 2;",
            "`id` is readonly",
        ),
    ] {
        assert_eq!(messages(body), [message], "body: {body}");
    }
}
