//! The members of a union tell themselves apart by one property.

use super::message;

#[test]
fn members_must_use_the_same_property() {
    assert_eq!(
        message(
            "interface A { kind: \"a\" }\ninterface B { type: \"b\" }\n\
             function f(x: A | B): void {}"
        ),
        "the members of a union must tell themselves apart by the same property"
    );
}

#[test]
fn a_text_and_a_boolean_do_not_mix() {
    assert_eq!(
        message(
            "interface A { ok: true }\ninterface B { status: \"b\" }\n\
             function f(x: A | B): void {}"
        ),
        "the members of a union must tell themselves apart by the same property"
    );
}
