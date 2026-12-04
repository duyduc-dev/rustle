//! An interface with an index signature.

use super::message;

#[test]
fn index_signatures_have_limits() {
    for (declaration, expected) in [
        (
            "interface D { [k: string]: number; name: string; }",
            "an interface with an index signature can have nothing else yet",
        ),
        (
            "interface D { [k: string]: number; [j: number]: number; }",
            "an interface with an index signature can have nothing else yet",
        ),
    ] {
        let source = format!("{declaration}\nfunction f(): void {{}}");
        assert_eq!(message(&source), expected, "declaration: {declaration}");
    }
}
