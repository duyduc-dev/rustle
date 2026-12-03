//! `abstract` classes: what is accepted, and the errors for what is not.

use super::message;
use tsrs_frontend::parse;

const SHAPE: &str =
    "abstract class A { abstract f(): number; g(): number { return this.f() + 1; } }";

#[test]
fn accepts_abstract_classes() {
    for source in [
        format!("{SHAPE} class B extends A {{ f(): number {{ return 1; }} }}"),
        // Never extended: still a type.
        format!("{SHAPE} function h(a: A): number {{ return a.g(); }}"),
        format!(
            "{SHAPE} abstract class C extends A {{ abstract h(): string; }} \
             class D extends C {{ f(): number {{ return 1; }} h(): string {{ return \"\"; }} }}"
        ),
    ] {
        parse("t.ts", &source).unwrap_or_else(|e| panic!("{e}\n{source}"));
    }
}

#[test]
fn rejects_what_abstract_classes_forbid() {
    let cases = [
        (
            format!("{SHAPE} function f(): void {{ const a = new A(); }}"),
            "cannot create an instance of the abstract class `A`",
        ),
        (
            format!("{SHAPE} class B extends A {{ }}"),
            "class `B` does not implement the abstract member `f` of `A`",
        ),
        (
            format!("{SHAPE} abstract class C extends A {{ }} class D extends C {{ }}"),
            "class `D` does not implement the abstract member `f` of `A`",
        ),
        (
            "abstract class A { abstract x: number; }".to_string(),
            "abstract properties are not supported yet",
        ),
        (
            "abstract class A { abstract get x(): number; }".to_string(),
            "abstract getters and setters are not supported yet",
        ),
        (
            "abstract class A { abstract static f(): number; }".to_string(),
            "'static' modifier cannot be used with 'abstract' modifier.",
        ),
        (
            "class A { abstract f(): number; }".to_string(),
            "abstract methods can only appear within an abstract class",
        ),
        (
            format!("{SHAPE} class B extends A {{ f(): string {{ return \"\"; }} }}"),
            "class `B` incorrectly extends `A`: `f` does not have the type that `A` declares",
        ),
    ];
    for (source, expected) in cases {
        assert_eq!(message(&source), expected, "{source}");
    }
}
