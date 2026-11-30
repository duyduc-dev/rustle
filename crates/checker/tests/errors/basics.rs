//! Conditions, operators, numbers and assignment.

use super::expect_error;

#[test]
fn conditions_must_be_boolean() {
    let message = "a condition must be a `boolean`, found `number`";
    expect_error("if (n) {}", message);
    expect_error("while (n) {}", message);
    expect_error("for (; n; ) {}", message);
    expect_error("if (i) {}", "a condition must be a `boolean`, found `i32`");
}

#[test]
fn operators_check_their_operands() {
    expect_error(
        "n = n + b;",
        "operator `+` needs numbers, found `number` and `boolean`",
    );
    expect_error(
        "b = b < b;",
        "operator `<` needs numbers, found `boolean` and `boolean`",
    );
    expect_error(
        "b = n && b;",
        "operator `&&` needs `boolean` operands, found `number` and `boolean`",
    );
    expect_error("b = n === b;", "cannot compare `number` with `boolean`");
    expect_error("b = !n;", "operator `!` needs a `boolean`, found `number`");
    expect_error("n = -b;", "operator `-` needs a number, found `boolean`");
}

#[test]
fn values_must_match_their_type() {
    expect_error(
        "let x: number = true;",
        "expected `number`, found `boolean`",
    );
    expect_error("b = 1;", "expected `boolean`, found `number`");
    expect_error("n = i < 1;", "expected `number`, found `boolean`");
}

#[test]
fn number_does_not_become_i32_by_itself() {
    let message = "expected `i32`, found `number`";
    expect_error("i = n;", message);
    expect_error("i = i / 2;", message);
    expect_error("i = i + n;", message);
    expect_error("i += n;", message);
    expect_error("two(n, n);", message);
}

#[test]
fn i32_literals_must_be_whole_and_in_range() {
    expect_error(
        "i = 1.5;",
        "`1.5` is not a whole number, so it cannot be an `i32`",
    );
    expect_error(
        "i += 0.5;",
        "`0.5` is not a whole number, so it cannot be an `i32`",
    );
    expect_error("i = 2147483648;", "`2147483648` does not fit in an `i32`");
    expect_error("i = -2147483649;", "`-2147483649` does not fit in an `i32`");
}

#[test]
fn compound_assignment() {
    expect_error(
        "i /= 2;",
        "`/=` produces a `number`, which cannot be stored in the `i32` variable `i`",
    );
    expect_error(
        "b += 1;",
        "`b` is a `boolean`, so it can only be assigned with `=`",
    );
    expect_error(
        "b++;",
        "`b` is a `boolean`, so it can only be assigned with `=`",
    );
    expect_error("n += b;", "expected `number`, found `boolean`");
}
