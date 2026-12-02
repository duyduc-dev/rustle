//! Classes that implement interfaces.

use super::errors;
use super::expect_accepted;

const SHAPE: &str = "interface Shape { name: string; area(): number; }\n\
    class Circle implements Shape { name: string = \"c\"; area(): number { return 1; } }\n\
    class Plain { name: string = \"p\"; area(): number { return 2; } }\n";

fn messages(source: &str) -> Vec<String> {
    errors(source).into_iter().map(|e| e.message).collect()
}

#[test]
fn a_class_must_have_what_the_interface_has() {
    for (class, message) in [
        (
            "class A implements Shape { name: string = \"a\"; }",
            "class `A` incorrectly implements `Shape`: method `area` is missing",
        ),
        (
            "class A implements Shape { area(): number { return 1; } }",
            "class `A` incorrectly implements `Shape`: property `name` is missing",
        ),
        (
            "class A implements Shape { name: number = 1; area(): number { return 1; } }",
            "class `A` incorrectly implements `Shape`: `name` is `number`, not `string`",
        ),
        (
            "class A implements Shape { name: string = \"a\"; area(): string { return \"\"; } }",
            "class `A` incorrectly implements `Shape`: `area` is `() => string`, not `() => number`",
        ),
        (
            "class A implements Shape { name: string = \"a\"; area: number = 1; }",
            "class `A` incorrectly implements `Shape`: `area` must be a method",
        ),
    ] {
        let source = format!("{SHAPE}{class}");
        assert_eq!(messages(&source), [message], "{class}");
    }
}

#[test]
fn only_what_implements_can_be_used() {
    for (body, message) in [
        (
            "const s: Shape = new Plain();",
            "expected `Shape`, found `Plain`",
        ),
        (
            "const s: Shape = { name: \"x\", area: (): number => 1 };",
            "an interface that a class implements cannot be made from an object literal",
        ),
        (
            "const s: Shape = new Circle(); s.name = \"z\";",
            "property `name` of `Shape` cannot be assigned: it is read through the interface",
        ),
        (
            "const s: Shape = new Circle(); const t: Circle = s;",
            "expected `Circle`, found `Shape`",
        ),
        (
            "const s: Shape = new Circle(); console.log(s);",
            "an interface that a class implements cannot be printed yet",
        ),
    ] {
        let source = format!("{SHAPE}function f(): void {{ {body} }}");
        assert_eq!(messages(&source), [message], "{body}");
    }
}

#[test]
fn implementors_are_accepted() {
    expect_accepted(&format!(
        "{SHAPE}function f(): number {{ const a: Shape = new Circle(); const b: Shape[] = [new Circle(), a]; \
         let c: Shape | null = null; c = new Circle(); return a.area() + b.length + a.name.length; }}"
    ));
}

#[test]
fn an_implemented_interface_has_no_optional_properties_yet() {
    let source = "interface Named { name?: string; }\n\
        class A implements Named { name: string | undefined = undefined; }";
    assert_eq!(
        messages(source),
        ["class `A` incorrectly implements `Named`: optional property `name` is not supported yet"]
    );
}
