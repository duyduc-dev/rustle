//! `"name" in value` on a union of objects.

use super::{errors, expect_accepted};

const HEAD: &str = "interface A { a: number; shared: number }\n\
                    interface B { b: string; shared: number }\n\
                    interface C { c: boolean }\n";

#[test]
fn in_narrows_a_union_of_objects() {
    expect_accepted(&format!(
        "{HEAD}function f(x: A | B | C): number {{ \
         if (\"a\" in x) {{ return x.a; }} \
         if (\"b\" in x) {{ return x.b.length; }} \
         return x.c ? 1 : 0; }}"
    ));
}

#[test]
fn in_must_name_one_member() {
    for (body, message) in [
        (
            "const r = \"zzz\" in x;",
            "no member of `A | B` has a property `zzz`",
        ),
        (
            "const r = \"shared\" in x;",
            "`shared` is a property of more than one member of `A | B`: use one that only one has",
        ),
        (
            "const r = 1 in x;",
            "write the property name as a text: `\"a\" in x`",
        ),
        (
            "if (\"a\" in x) { return x.b; }",
            "property `b` does not exist on `A`",
        ),
    ] {
        let source = format!("{HEAD}function f(x: A | B): number {{ {body} return 0; }}");
        let found = errors(&source);
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert_eq!(found[0].message, message, "{body}");
    }
}

#[test]
fn objects_of_an_untagged_union_are_told_by_their_properties() {
    for (body, message) in [
        (
            "const x: A | B = { a: 1, b: \"s\" };",
            "this object is none of `A | B`",
        ),
        (
            "const x: A | B = { c: 1 };",
            "this object is none of `A | B`",
        ),
        (
            "const x: A | B = JSON.parse(\"{}\");",
            "`JSON.parse` cannot make a union of objects with no `kind`: JSON cannot tell them apart",
        ),
    ] {
        let source = format!("{HEAD}function f(): void {{ {body} }}");
        let found = errors(&source);
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert_eq!(found[0].message, message, "{body}");
    }
}
