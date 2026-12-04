//! Rules for `keyof`.

use super::message;

const BASE: &str = "interface P { x: number; y: number }\ninterface E {}\n";

#[test]
fn keyof_has_rules() {
    for (body, expected) in [
        (
            "const k: keyof number = \"x\";",
            "`keyof` needs an interface, a class or an object type: `number` is none of them",
        ),
        ("const k: keyof Nope = \"x\";", "cannot find type `Nope`"),
        (
            "const k: keyof E = \"x\";",
            "`keyof E` is nothing: `E` has no properties",
        ),
        (
            "const k: keyof Partial<P> = \"x\";",
            "`keyof` of `Partial<P>` is not supported yet: write `keyof` of the type it is made from",
        ),
    ] {
        let source = format!("{BASE}function f(): void {{ {body} }}");
        assert_eq!(message(&source), expected, "body: {body}");
    }
}
