//! `T extends X` on generic classes and interfaces.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    "interface Named { name: string; }\n\
     interface Person { name: string; age: number; }\n\
     interface Other { title: string; }\n\
     class Dog implements Named { name: string = \"d\"; }\n\
     class Shelf<T extends Named> { items: T[] = []; add(x: T): void { this.items.push(x); } first(): string { return this.items[0].name; } }\n\
     class Total<T extends number> { sum: number = 0; add(x: T): void { this.sum += x; } }\n\
     interface Holder<T extends Named> { item: T; }\n"
        .to_string()
        + &format!(
            "function f(p: Person, o: Other, d: Dog, n: number, t: string): void {{ {body} }}"
        )
}

#[test]
fn bounds_on_types_are_accepted() {
    expect_accepted(&source(
        "const a = new Shelf<Person>(); a.add(p); const b: Shelf<Dog> = new Shelf<Dog>(); b.add(d); \
         const c = new Total<number>(); c.add(n); \
         const h: Holder<Person> = { item: p };",
    ));
}

#[test]
fn bounds_on_types_are_checked() {
    for (body, message) in [
        (
            "const a = new Shelf<Other>();",
            "type argument `Other` for `T` of `Shelf` does not satisfy `Named`",
        ),
        (
            "const a: Shelf<string> | null = null;",
            "type argument `string` for `T` of `Shelf` does not satisfy `Named`",
        ),
        (
            "const c = new Total<string>();",
            "type argument `string` for `T` of `Total` does not satisfy `number`",
        ),
        (
            "const h: Holder<Other> = { item: o };",
            "type argument `Other` for `T` of `Holder` does not satisfy `Named`",
        ),
    ] {
        let messages: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, [message], "body: {body}");
    }
}
