//! Rules for `Partial`, `Required`, `Readonly`, `Pick` and `Omit`.

use super::message;

const BASE: &str = "interface U { id: i32; name: string }\nclass C { x: i32 = 0; }\n";

#[test]
fn utility_types_have_rules() {
    for (body, expected) in [
        (
            "const p: Pick<U, \"nope\"> = { id: 1 };",
            "`U` has no property `nope`",
        ),
        (
            "const p: Partial<i32> = 1;",
            "`Partial` needs an interface or an object type, found `i32`",
        ),
        (
            "const p: Partial<number> = 1;",
            "`Partial` needs an interface or an object type, found this type",
        ),
        (
            "const p: Partial<C> = { x: 1 };",
            "`Partial` needs an interface or an object type: `C` is a class",
        ),
        (
            "const p: Partial<U, U> = {};",
            "`Partial` needs one type, as in `Partial<User>`",
        ),
        (
            "const p: Pick<U> = {};",
            "`Pick` needs the type and the names, as in `Pick<User, \"id\">`",
        ),
        (
            "const p: Omit<U, string> = {};",
            "write the names as texts, as in `\"id\" | \"name\"`",
        ),
        ("const p: Partial<Nope> = {};", "cannot find type `Nope`"),
    ] {
        let source = format!("{BASE}function f(): void {{ {body} }}");
        assert_eq!(message(&source), expected, "body: {body}");
    }
}
