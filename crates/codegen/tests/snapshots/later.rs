//! Generated Rust that must stay as in `tests/snapshots/`: later programs.

use super::check;

#[test]
fn float_division() {
    check("tests/run/float_division.ts");
}

#[test]
fn integers() {
    check("tests/run/integers.ts");
}

#[test]
fn closures() {
    check("examples/closures.ts");
}

#[test]
fn unions() {
    check("examples/unions.ts");
}

#[test]
fn shapes() {
    check("examples/shapes.ts");
}

#[test]
fn empty_exports() {
    check("tests/run/empty_exports.ts");
}

#[test]
fn modules() {
    check("tests/run/modules.ts");
}

#[test]
fn same_names() {
    check("tests/run/same_names.ts");
}

#[test]
fn array_exports() {
    check("tests/run/array_exports.ts");
}

#[test]
fn loop_counters() {
    check("tests/run/loop_counters.ts");
}

#[test]
fn lent_items() {
    check("tests/run/lent_items.ts");
}

#[test]
fn counter_remainders() {
    check("tests/run/counter_remainders.ts");
}

#[test]
fn push_many() {
    check("tests/run/push_many.ts");
}

#[test]
fn records() {
    check("tests/run/records.ts");
}

#[test]
fn char_codes() {
    check("tests/run/char_codes.ts");
}

#[test]
fn array_from_length() {
    check("tests/run/array_from_length.ts");
}

#[test]
fn list_extremes() {
    check("tests/run/list_extremes.ts");
}

#[test]
fn rest_parameters() {
    check("tests/run/rest_parameters.ts");
}
