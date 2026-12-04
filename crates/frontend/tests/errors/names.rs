//! Names, scopes and jumps.

use super::expect_body_error;
use super::expect_error;
use tsrs_frontend::parse;

#[test]
fn rejects_bad_names() {
    expect_body_error("n = missing;", "cannot find name `missing`");
    expect_body_error("n = Missing;", "cannot find name `Missing`");
    expect_body_error("missing();", "cannot find function `missing`");
    // A Rust function that exists but was not declared in this file.
    expect_body_error("drop(n);", "cannot find function `drop`");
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

#[test]
fn knows_what_closures_capture() {
    let program = parse(
        "t.ts",
        "function f(a: number): void { let b: number = 0; let c: number = 0; \
         const g: () => void = (): void => { const h: () => void = (): void => { b = a; }; }; \
         c = 1; }",
    )
    .unwrap();
    let function = &program.functions[0];
    // Parameters and variables are numbered in order: a, b, c, g, h.
    let mut captured: Vec<_> = function.captured.iter().copied().collect();
    captured.sort();
    assert_eq!(captured, [0, 1]);
    assert_eq!(
        function.assigned_by_closures.iter().collect::<Vec<_>>(),
        [&1]
    );
}
