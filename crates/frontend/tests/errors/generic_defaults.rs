//! `<T = number>` on a class, an interface or a type.

use super::message;

#[test]
fn defaults_have_rules() {
    assert_eq!(
        message("class B<T = number, U> { v: T; }"),
        "a required type parameter cannot follow one with a default"
    );
    assert_eq!(
        message("function f<T = number>(x: T): T { return x; }"),
        "a default for a type parameter is only supported on a class, an interface or a type"
    );
    assert_eq!(
        message("class B<T = number, U = string> { v: T; }\nfunction f(b: B<1, 2, 3>): void {}"),
        "`B` expects 0 to 2 type arguments, found 3"
    );
    assert_eq!(
        message("class B<T, U = string> { v: T; }\nfunction f(b: B): void {}"),
        "`B` expects 2 type arguments, found 0"
    );
}
