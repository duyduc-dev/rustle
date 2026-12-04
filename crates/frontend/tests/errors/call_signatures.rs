//! An interface with a call signature.

use super::message;

#[test]
fn call_signatures_have_limits() {
    for (declaration, expected) in [
        (
            "interface F { (a: number): number; name: string; }",
            "an interface with a call signature can have nothing else yet",
        ),
        (
            "interface F { (a: number): number; (a: string): string; }",
            "an interface with a call signature can have nothing else yet",
        ),
        (
            "interface F { <T>(a: T): T; }",
            "generic and `this` types are not supported",
        ),
        (
            "interface F { new (a: number): number; }",
            "interfaces can only declare properties and methods so far",
        ),
    ] {
        let source = format!("{declaration}\nfunction f(): void {{}}");
        assert_eq!(message(&source), expected, "declaration: {declaration}");
    }
}
