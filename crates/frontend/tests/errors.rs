//! Source that must be rejected, with the position and message we report.

use tsrs_frontend::parse;

/// Checks the whole `file:line:col: error: message` line.
fn expect_error(source: &str, expected: &str) {
    match parse("t.ts", source) {
        Ok(_) => panic!("expected an error for:\n{source}"),
        Err(diagnostic) => assert_eq!(diagnostic.to_string(), expected, "source:\n{source}"),
    }
}

/// Wraps statements in a function and checks only the message.
fn expect_body_error(body: &str, message: &str) {
    let source = format!("function f(n: number): void {{\n{body}\n}}");
    match parse("t.ts", &source) {
        Ok(_) => panic!("expected an error for:\n{source}"),
        Err(diagnostic) => assert_eq!(diagnostic.message, message, "source:\n{source}"),
    }
}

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
fn requires_annotations() {
    expect_error(
        "function f(n): void {}",
        "t.ts:1:12: error: parameter `n` needs a type annotation",
    );
    expect_error(
        "function f() {}",
        "t.ts:1:1: error: function `f` needs a return type annotation",
    );
    expect_body_error("let x = 1;", "variable `x` needs a type annotation");
    expect_body_error("let x: number;", "variable `x` needs an initial value");
}

#[test]
fn rejects_unsupported_types() {
    expect_error(
        "function f(s: symbol): void {}",
        "t.ts:1:15: error: unsupported type",
    );
    expect_body_error("let x: void = 1;", "unsupported type");
    expect_body_error("let x: Foo = 1;", "unsupported type");
    expect_body_error("let x: i32<number> = 1;", "unsupported type");
}

#[test]
fn rejects_unsupported_syntax() {
    expect_body_error(
        "n == 1;",
        "only calls and assignments can be used as statements",
    );
    expect_body_error("if (n == 1) {}", "use `===` instead of `==`");
    expect_body_error("if (n != 1) {}", "use `!==` instead of `!=`");
    expect_body_error("n = n ** 2;", "operator `**` is not supported yet");
    expect_body_error("n = n | 0;", "operator `|` is not supported yet");
    expect_body_error("n ||= 1;", "operator `||=` is not supported");
    expect_body_error("n = Math.floor(n);", "`Math.floor` is not supported");
    expect_body_error("n = Math.PI;", "`Math.PI` is not supported");
    expect_body_error("n = n.size;", "property `size` is not supported yet");
    expect_body_error("n = n?.length;", "optional chaining `?.` is not supported");
    expect_body_error(
        "(n > 0 ? f : f)(n);",
        "only direct calls to functions declared in this file, and methods, are supported",
    );
    expect_body_error(
        "n = n > 0 ? 1 : 2;",
        "the `? :` operator is not supported yet",
    );
    expect_body_error(
        "n = n++;",
        "assignments, `++` and `--` can only be used as statements",
    );
    expect_body_error(
        "do { n--; } while (n > 0);",
        "`do ... while` is not supported yet",
    );
    expect_body_error("a: while (true) {}", "labels are not supported");
    expect_body_error(
        "function g(): void {}",
        "nested functions are not supported yet",
    );
    expect_error(
        "const x: number = 1;",
        "t.ts:1:1: error: only function declarations are allowed at the top level",
    );
    expect_error(
        "async function f(): void {}",
        "t.ts:1:1: error: async functions are not supported yet",
    );
}

#[test]
fn rejects_unsupported_string_syntax() {
    expect_body_error("n = tag`x`;", "tagged templates are not supported");
}

#[test]
fn rejects_unsupported_array_syntax() {
    let message = "spread `...` and empty slots are not supported in arrays";
    expect_body_error("let a: number[] = [1, , 2];", message);
    expect_body_error("let a: number[] = [...a];", message);
    expect_body_error(
        "n.length = 0;",
        "only variables and array elements can be assigned to",
    );
    expect_body_error("let a: readonly number[] = [];", "unsupported type");
    expect_body_error(
        "for (n of [1]) {}",
        "declare the loop variable here: `for (const item of items)`",
    );
    expect_body_error(
        "for (const a of a) {}",
        "`a` is used before its declaration",
    );
    expect_body_error(
        "for (const x of [1]) { x = 2; }",
        "cannot assign to `x` because it is a constant",
    );
}

#[test]
fn rejects_bad_names() {
    expect_body_error("n = missing;", "cannot find name `missing`");
    expect_body_error("n = NaN;", "cannot find name `NaN`");
    expect_body_error("missing();", "cannot find function `missing`");
    // A Rust function that exists but was not declared in this file.
    expect_body_error("drop(n);", "cannot find function `drop`");
    expect_body_error("n();", "`n` is not a function");
    expect_body_error(
        "n = f;",
        "`f` is a function and can only be called (closures come in M5)",
    );
    expect_body_error("let __x: number = 1;", "`__x` is a reserved name");
    expect_body_error(
        "let $x: number = 1;",
        "`$x`: names may only use ASCII letters, digits and `_`",
    );
    expect_error(
        "export function wasm(): void {}",
        "t.ts:1:17: error: `wasm` is a reserved name and cannot be exported",
    );
}

#[test]
fn allows_reserved_export_names_on_private_functions() {
    assert!(parse("t.ts", "function wasm(): void {}").is_ok());
}

#[test]
fn rejects_redeclaring_builtins() {
    expect_error(
        "function toI32(x: number): number { return x; }",
        "t.ts:1:10: error: `toI32` is a built-in function",
    );
    expect_body_error("let toI32: number = 1;", "`toI32` is a built-in function");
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
         = help: the types supported so far are `number`, `i32`, `boolean`, `string` and arrays of these"
    );
}

#[test]
fn rejects_redeclaration() {
    expect_body_error(
        "let x: number = 1;\nlet x: number = 2;",
        "`x` is already declared in this scope",
    );
    expect_body_error(
        "let n: number = 1;",
        "`n` is already declared in this scope",
    );
    expect_error(
        "function f(): void {}\nfunction f(): void {}",
        "t.ts:2:10: error: function `f` is declared twice",
    );
}

#[test]
fn rejects_use_before_declaration() {
    expect_body_error(
        "let x: number = x + 1;",
        "`x` is used before its declaration",
    );
    // In Rust this would silently read the outer `x`. In TS it is an error.
    expect_body_error(
        "let x: number = 1;\n{\n  n = x;\n  let x: number = 2;\n}",
        "`x` is used before its declaration",
    );
}

#[test]
fn rejects_assignment_to_constants() {
    expect_body_error(
        "const x: number = 1;\nx = 2;",
        "cannot assign to `x` because it is a constant",
    );
    expect_body_error(
        "for (const i: number = 0; i < n; i++) {}",
        "cannot assign to `i` because it is a constant",
    );
}

#[test]
fn rejects_jumps_outside_loops() {
    expect_body_error("break;", "`break` is only allowed inside a loop");
    expect_body_error("continue;", "`continue` is only allowed inside a loop");
}
