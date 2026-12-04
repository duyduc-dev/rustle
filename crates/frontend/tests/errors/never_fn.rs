//! `never` is the return type of a function or a method, and nothing else yet.

use super::message;

#[test]
fn never_has_one_place() {
    for (source, expected) in [
        (
            "const g = (): never => { throw new Error(\"x\"); };",
            "`never` is only supported as the return type of a function or a method",
        ),
        (
            "interface I { f(): never }",
            "`never` is only supported as the return type of a function or a method",
        ),
        (
            "abstract class A { abstract f(): never; }",
            "an abstract method cannot return `never` yet",
        ),
        (
            "class A { f(): never { throw new Error(\"x\"); } } class B extends A { }",
            "a method of a class that others extend cannot return `never` yet",
        ),
    ] {
        assert_eq!(message(source), expected, "{source}");
    }
}
