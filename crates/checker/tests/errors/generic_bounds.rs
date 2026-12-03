//! `T extends X` on generic functions and methods.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    "interface Named { name: string; }\n\
     interface Person { name: string; age: number; }\n\
     interface Other { title: string; }\n\
     class Dog implements Named { name: string = \"d\"; }\n\
     class Cat { name: string = \"c\"; }\n\
     function nameOf<T extends Named>(x: T): string { return x.name; }\n\
     function double<T extends number>(x: T): number { return x * 2; }\n\
     function show<T extends number | string>(x: T): string { return `${x}`; }\n\
     class Util { longest<T extends Named>(a: T, b: T): T { return a.name.length >= b.name.length ? a : b; } }\n"
        .to_string()
        + &format!(
            "function f(n: number, t: string, p: Person, o: Other, d: Dog, c: Cat, u: Util): void {{ {body} }}"
        )
}

#[test]
fn bounds_are_accepted() {
    expect_accepted(&source(
        "const a: string = nameOf(p) + nameOf(d) + nameOf(c); const b = double(n); \
         const s = show(n) + show(t); const l: Person = u.longest(p, p); \
         const m = nameOf<Person>(p);",
    ));
}

#[test]
fn bounds_are_checked() {
    for (body, message) in [
        (
            "nameOf(o);",
            "type argument `Other` for `T` of `nameOf` does not satisfy `Named`",
        ),
        (
            "double(t);",
            "type argument `string` for `T` of `double` does not satisfy `number`",
        ),
        (
            "show(true);",
            "type argument `boolean` for `T` of `show` does not satisfy `number | string`",
        ),
        (
            "nameOf<Other>(o);",
            "type argument `Other` for `T` of `nameOf` does not satisfy `Named`",
        ),
        (
            "u.longest(p, o);",
            "type argument `T` of `longest` is `Person`, but this is a `Other`",
        ),
    ] {
        let messages: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, [message], "body: {body}");
    }
}
