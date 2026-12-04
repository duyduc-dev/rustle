//! `#name` members.

use super::message;

#[test]
fn a_private_name_is_apart_from_a_plain_one_only_by_its_underscore() {
    assert_eq!(
        message("class A { #x: number = 1; _x: number = 2; }"),
        "`_x` is declared twice"
    );
}
