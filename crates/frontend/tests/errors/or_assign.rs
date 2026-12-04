//! `||=` on an element of a record or a list.

use super::message;

#[test]
fn only_a_value_that_is_never_falsy_will_do() {
    for source in [
        "function f(r: Record<string, number>): void { r[\"a\"] ||= 5; }",
        "function f(r: Record<string, boolean>): void { r[\"a\"] &&= true; }",
    ] {
        let found = message(source);
        assert!(
            found.contains("on an element works only with a list, an object or a `new` object"),
            "{source}: {found}"
        );
    }
}

#[test]
fn a_list_on_the_right_is_the_same_as_nullish() {
    for source in [
        "function f(r: Record<string, number[]>): void { r[\"a\"] ||= []; }",
        "function f(r: Record<string, number[]>): void { (r[\"a\"] ||= []).push(1); }",
        "function f(m: Map<string, number> | undefined): void { m ||= new Map<string, number>(); }",
    ] {
        assert!(tsrs_frontend::parse("t.ts", source).is_ok(), "{source}");
    }
}
