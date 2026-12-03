//! `instanceof` with the classes of the program.

use super::errors;
use super::expect_accepted;

const BASE: &str = "interface Animal { name: string; speak(): string; }\n\
    class Dog implements Animal { name: string = \"d\"; speak(): string { return \"w\"; } fetch(): string { return \"f\"; } }\n\
    class Cat implements Animal { name: string = \"c\"; speak(): string { return \"m\"; } }\n\
    class Stone { weight: number = 1; }\n\
    class Vehicle { wheels: number = 4; }\n\
    class Car extends Vehicle { doors: number = 4; }\n";

fn messages(body: &str) -> Vec<String> {
    let source =
        format!("{BASE}function f(a: Animal, s: Stone, v: Vehicle, n: number): void {{ {body} }}");
    errors(&source).into_iter().map(|e| e.message).collect()
}

#[test]
fn a_class_narrows_what_it_is_checked_against() {
    expect_accepted(&format!(
        "{BASE}function f(a: Animal | null, v: Vehicle): string {{ \
         if (a instanceof Dog) {{ return a.fetch(); }} \
         if (v instanceof Car) {{ return \"\" + v.doors; }} \
         return a instanceof Cat ? a.speak() : \"\"; }}"
    ));
}

#[test]
fn instanceof_is_checked() {
    for (body, message) in [
        // Outside the `if`, `a` is still an `Animal`.
        (
            "if (a instanceof Dog) { } const d: Dog = a;",
            "expected `Dog`, found `Animal`",
        ),
        (
            "const x = s instanceof Stone;",
            "`instanceof` needs a value of an interface or a base class, found `Stone`",
        ),
        (
            "const x = n instanceof Dog;",
            "`instanceof` needs a value of an interface or a base class, found `number`",
        ),
        (
            "const x = a instanceof Stone;",
            "a value of `Animal` can never be a `Stone`: `Stone` does not implement `Animal`",
        ),
        (
            "const x = v instanceof Dog;",
            "a value of `Vehicle` can never be a `Dog`: `Dog` does not implement `Vehicle`",
        ),
        (
            "if (a instanceof Dog) { a = new Cat(); a.fetch(); }",
            "method `fetch` does not exist on `Animal`",
        ),
    ] {
        assert_eq!(messages(body), [message], "{body}");
    }
}
