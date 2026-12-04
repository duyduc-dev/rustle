//! What an intersection may be made of.

use super::message;

#[test]
fn intersections_have_rules() {
    for (source, expected) in [
        (
            "interface A { a: i32 }\nclass K { k: i32 = 1; }\nfunction f(x: A & K): void {}",
            "`&` needs interfaces or object types: `K` is a class or generic",
        ),
        (
            "interface A { a: i32 }\ninterface B { a: string }\nfunction f(x: A & B): void {}",
            "`a` has two different types in `&`",
        ),
        (
            "interface A { a: i32 }\nfunction f(x: A & i32): void {}",
            "`&` needs an interface or an object type, found `i32`",
        ),
    ] {
        assert_eq!(message(source), expected, "{source}");
    }
}
