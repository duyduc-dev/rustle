//! Classes that extend classes.

use super::errors;
use super::expect_accepted;

const ANIMALS: &str = "class Animal { name: string = \"a\"; speak(): string { return \"...\"; } \
    protected hidden(): number { return 1; } }\n\
    class Dog extends Animal { tricks: number = 1; speak(): string { return \"woof\"; } }\n\
    class Cat extends Animal { }\n";

fn messages(source: &str) -> Vec<String> {
    errors(source).into_iter().map(|e| e.message).collect()
}

#[test]
fn a_subclass_is_its_base_and_no_more() {
    for (body, message) in [
        (
            "const a: Animal = new Animal(); const d: Dog = a;",
            "expected `Dog`, found `Animal`",
        ),
        (
            "const d: Dog = new Dog(); const c: Cat = d;",
            "expected `Cat`, found `Dog`",
        ),
        (
            "const a: Animal = new Dog(); a.tricks = 2;",
            "property `tricks` does not exist on `Animal`",
        ),
        (
            "const a: Animal = new Dog(); a.hidden();",
            "method `hidden` does not exist on `Animal`",
        ),
        (
            "const a: Animal = new Dog(); console.log(a);",
            "an interface that a class implements cannot be printed yet",
        ),
    ] {
        let source = format!("{ANIMALS}function f(): void {{ {body} }}");
        assert_eq!(messages(&source), [message], "{body}");
    }
}

#[test]
fn overrides_must_match() {
    let source =
        "class A { f(): number { return 1; } } class B extends A { f(): string { return \"\"; } }";
    let message = "class `B` incorrectly implements `A`: `f` is `() => string`, not `() => number`";
    assert_eq!(messages(source), [message]);
}

#[test]
fn subclasses_are_accepted() {
    expect_accepted(&format!(
        "{ANIMALS}function f(): number {{ const a: Animal = new Dog(); const b: Animal[] = [new Cat(), a]; \
         let c: Animal | null = null; c = new Dog(); const d = new Dog(); \
         return a.name.length + b.length + d.tricks + d.speak().length; }}"
    ));
}
