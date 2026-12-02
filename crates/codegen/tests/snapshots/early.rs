//! Generated Rust that must stay as in `tests/snapshots/`: early programs.

use super::{check, generated};

#[test]
fn global_narrowing() {
    check("tests/run/global_narrowing.ts");
}

#[test]
fn enums() {
    check("tests/run/enums.ts");
}

#[test]
fn throws() {
    let rust = generated("tests/run/throws.ts");
    check("tests/run/throws.ts");
    // A function that can throw returns a `Result`; one that cannot does not.
    assert!(
        rust.contains("fn check(n: i32) -> Result<i32, Error>"),
        "{rust}"
    );
    assert!(rust.contains("fn safe(n: i32) -> Str {"), "{rust}");
}

#[test]
fn weak_refs() {
    let rust = generated("tests/run/weak_refs.ts");
    check("tests/run/weak_refs.ts");
    // `Tree` can refer to itself through `children`, so it is registered. `Leaf` and
    // `Owner` only come back through a `WeakRef`, so they are not.
    assert!(rust.contains("Collect for Tree"), "{rust}");
    assert!(!rust.contains("Collect for Leaf"), "{rust}");
    assert!(!rust.contains("Collect for Owner"), "{rust}");
}

#[test]
fn lowercase_type_names_do_not_make_rustc_warn() {
    let rust = generated("tests/run/lowercase_types.ts");
    assert!(rust.contains("non_camel_case_types"), "{rust}");
}

#[test]
fn conditional() {
    check("tests/run/conditional.ts");
}

#[test]
fn math() {
    check("tests/run/math.ts");
}

#[test]
fn string_methods() {
    check("tests/run/string_methods.ts");
}

#[test]
fn console() {
    check("tests/run/console.ts");
}

#[test]
fn array_methods() {
    check("tests/run/array_methods.ts");
}

#[test]
fn numbers() {
    check("tests/run/numbers.ts");
}

#[test]
fn globals() {
    check("tests/run/globals.ts");
}

#[test]
fn operators() {
    check("tests/run/operators.ts");
}

#[test]
fn optional() {
    check("tests/run/optional.ts");
}

#[test]
fn maps() {
    check("tests/run/maps.ts");
}

#[test]
fn destructure() {
    check("tests/run/destructure.ts");
}

#[test]
fn sorting_words() {
    check("tests/run/sorting_words.ts");
}

#[test]
fn optional_properties() {
    check("tests/run/optional_properties.ts");
}
