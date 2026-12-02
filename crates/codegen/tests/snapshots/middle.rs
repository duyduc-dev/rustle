//! Generated Rust that must stay as in `tests/snapshots/`: middle programs.

use super::check;

#[test]
fn direct_undefined() {
    check("tests/run/direct_undefined.ts");
}

#[test]
fn walking() {
    check("tests/run/walking.ts");
}

#[test]
fn throwing() {
    check("tests/run/throwing.ts");
}

#[test]
fn more_arrays() {
    check("tests/run/more_arrays.ts");
}

#[test]
fn defaults() {
    check("tests/run/defaults.ts");
}

#[test]
fn text_unions() {
    check("tests/run/text_unions.ts");
}

#[test]
fn spread() {
    check("tests/run/spread.ts");
}

#[test]
fn todo() {
    check("examples/todo.ts");
}

#[test]
fn counter() {
    check("examples/counter.ts");
}

#[test]
fn page() {
    check("tests/dom/page.ts");
}

#[test]
fn fib() {
    check("examples/fib.ts");
}

#[test]
fn semantics() {
    check("tests/run/semantics.ts");
}

#[test]
fn nullable() {
    check("tests/run/nullable.ts");
}

#[test]
fn overflow() {
    check("tests/run/overflow.ts");
}

#[test]
fn remainder() {
    check("tests/run/remainder.ts");
}

#[test]
fn objects() {
    check("tests/run/objects.ts");
}

#[test]
fn arrays() {
    check("tests/run/arrays.ts");
}

#[test]
fn strings() {
    check("tests/run/strings.ts");
}
