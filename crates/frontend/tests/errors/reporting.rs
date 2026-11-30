//! Positions and how errors are shown.

use super::expect_error;
use tsrs_frontend::parse;

#[test]
fn reports_line_and_column() {
    expect_error(
        "function f(): void {\n  var x: number = 1;\n}",
        "t.ts:2:3: error: `var` is not supported: use `let` or `const`",
    );
}

#[test]
fn counts_columns_in_characters_not_bytes() {
    // `é` is two bytes in UTF-8 but one column.
    expect_error(
        "function f(): void { /* é */ var x: number = 1; }",
        "t.ts:1:30: error: `var` is not supported: use `let` or `const`",
    );
}

#[test]
fn reports_syntax_errors() {
    let error = parse("t.ts", "function f(: void {}").unwrap_err();
    assert_eq!(error.line, 1);
}

#[test]
fn renders_the_source_line_a_caret_and_help() {
    let source = "function f(s: symbol): void {}";
    let error = parse("t.ts", source).unwrap_err();
    assert_eq!(
        error.render(source),
        "t.ts:1:15: error: unsupported type\n  \
         1 | function f(s: symbol): void {}\n    \
         |               ^\n    \
         = help: the types supported so far are `number`, `i32`, `boolean`, `string`, interfaces, classes and arrays of these"
    );
}

#[test]
fn rendering_many_errors_matches_rendering_each() {
    let source = "function f(s: symbol): void {}\nfunction g(): void {}";
    let error = parse("t.ts", source).unwrap_err();
    let both = vec![error.clone(), error.clone()];
    assert_eq!(
        tsrs_frontend::Diagnostic::render_all(&both, source),
        [error.render(source), error.render(source)]
    );
}
