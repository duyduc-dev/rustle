//! `extends` between interfaces.

use super::errors;
use super::expect_accepted;

fn messages(source: &str) -> Vec<String> {
    errors(source).into_iter().map(|e| e.message).collect()
}

const BASE: &str = "interface Named { name: string; }\n\
    interface Aged extends Named { age: number; }\n\
    interface Other { name: string; }\n";

#[test]
fn a_child_is_its_parent_and_no_more() {
    for (body, message) in [
        (
            "const a: Named = { name: \"x\" }; const b: Aged = a;",
            "expected `Aged`, found `Named`",
        ),
        (
            "const a: Aged = { name: \"x\" };",
            "this `Aged` is missing `age`",
        ),
        (
            "const a: Aged = { name: \"x\", age: 1 }; const o: Other = a;",
            "expected `Other`, found `Aged`",
        ),
        (
            "const a: Aged = { name: \"x\", age: 1 }; a.size = 1;",
            "property `size` does not exist on `Aged`",
        ),
    ] {
        let source = format!("{BASE}function f(): void {{ {body} }}");
        assert_eq!(messages(&source), [message], "{body}");
    }
}

#[test]
fn what_cannot_be_extended_yet() {
    for (source, message) in [
        (
            "interface A { kind: \"a\"; } interface B extends A { y: number; }",
            "an interface with a `kind` cannot be extended or implemented yet",
        ),
        (
            "interface A { x?: number; } interface B extends A { y: number; }",
            "optional property `x` is not supported in an interface that is extended or implemented yet",
        ),
    ] {
        assert_eq!(messages(source), [message], "{source}");
    }
}

#[test]
fn extending_is_accepted() {
    expect_accepted(&format!(
        "{BASE}class S implements Aged {{ name: string = \"s\"; age: number = 1; }}\n\
         function f(): number {{ const a: Aged = {{ name: \"x\", age: 1 }}; const n: Named = a; \
         const c: Named = new S(); a.age += 1; return a.age + n.name.length + c.name.length; }}"
    ));
}
