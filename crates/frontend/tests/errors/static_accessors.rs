//! `static get` and `static set`.

use super::message;

#[test]
fn static_accessors_have_rules() {
    for (class, expected) in [
        (
            "class A { static get v(): number { return 1; } } function g(): void { A.v = 2; }",
            "`A.v` has only a getter, so it cannot be assigned",
        ),
        (
            "class A { static set v(n: number) {} } function g(): number { return A.v; }",
            "`A.v` has only a setter, so it cannot be read",
        ),
        (
            "class A { static get v(): number { return 1; } static get v(): number { return 2; } }",
            "`v` is declared twice",
        ),
        (
            "class A { static get v(): number { return 1; } static set v(n: number) {} } function g(): void { A.v += 2; }",
            "`+=` on a static getter and setter is not supported yet: write `A.v = A.v + ...`",
        ),
    ] {
        let source = format!("{class}\nfunction f(): void {{}}");
        assert_eq!(message(&source), expected, "class: {class}");
    }
}
