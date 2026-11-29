//! Type errors that must be reported, and programs that must be accepted.

use tsrs_checker::check;
use tsrs_frontend::Diagnostic;
use tsrs_frontend::parse;

fn errors(source: &str) -> Vec<Diagnostic> {
    let program = parse("t.ts", source).unwrap_or_else(|error| panic!("{error}\n{source}"));
    match check(&program) {
        Ok(_) => Vec::new(),
        Err(errors) => errors,
    }
}

/// Wraps statements in a function that has one variable of each type, and
/// expects exactly one error with this message.
fn expect_error(body: &str, message: &str) {
    let source = format!(
        "function f(n: number, i: i32, b: boolean): void {{\n{body}\n}}\n\
         function two(a: number, c: i32): number {{ return a + c; }}\n\
         function log(): void {{}}"
    );
    let messages: Vec<String> = errors(&source).into_iter().map(|e| e.message).collect();
    assert_eq!(messages, [message], "source:\n{source}");
}

fn expect_accepted(source: &str) {
    assert_eq!(errors(source), [], "source:\n{source}");
}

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

#[test]
fn calls() {
    expect_error("two(n);", "`two` expects 2 arguments, found 1");
    expect_error("log(1);", "`log` expects 0 arguments, found 1");
    expect_error("two(b, i);", "expected `number`, found `boolean`");
    expect_error("n = log();", "`log` does not return a value");
    expect_error("n = 1 + log();", "`log` does not return a value");
    expect_error("toI32();", "`toI32` expects 1 argument, found 0");
    expect_error("i = toI32(b);", "expected `number`, found `boolean`");
}

#[test]
fn returns() {
    expect_error(
        "return 1;",
        "function `f` returns `void`, so `return` cannot have a value",
    );
    expect_error(
        "return two(n, i);",
        "function `f` returns `void`, so `return` cannot have a value",
    );
    let messages =
        |source| -> Vec<String> { errors(source).into_iter().map(|e| e.message).collect() };
    assert_eq!(
        messages("function g(): number { return; }"),
        ["`return` needs a value of type `number`"]
    );
    assert_eq!(
        messages("function g(): i32 { return 1.5; }"),
        ["`1.5` is not a whole number, so it cannot be an `i32`"]
    );
}

#[test]
fn every_path_must_return() {
    let missing = [
        "",
        "if (b) { return 1; }",
        "if (b) { return 1; } else if (b) { return 2; }",
        "while (b) { return 1; }",
        "for (let i: i32 = 0; i < 3; i++) { return 1; }",
        "while (true) { break; }",
        "while (true) { if (b) { break; } return 1; }",
        // Never reached, but `rustc` counts it too.
        "while (true) { return 1; break; }",
        "for (;;) { { break; } }",
    ];
    for body in missing {
        let source = format!("function g(b: boolean): number {{ {body} }}");
        let found = errors(&source);
        assert_eq!(found.len(), 1, "{source}");
        assert_eq!(
            found[0].message,
            "function `g` does not return a value on every path"
        );
    }
}

#[test]
fn accepts_functions_that_always_return() {
    let complete = [
        "return 1;",
        "{ return 1; }",
        "if (b) { return 1; } else { return 2; }",
        "if (b) { return 1; } else if (b) { return 2; } else { return 3; }",
        "while (true) {}",
        "while (true) { return 1; }",
        "for (;;) { if (b) { return 1; } }",
        "for (let i: i32 = 0; ; i++) { if (i > 3) { return i; } }",
        "while (true) { while (b) { break; } }",
        "return 1; return 2;",
    ];
    for body in complete {
        expect_accepted(&format!("function g(b: boolean): number {{ {body} }}"));
    }
}

#[test]
fn accepts_mixing_i32_into_number() {
    expect_accepted(
        "function g(i: i32, n: number): number {
           let a: number = i;
           a += i;
           let c: i32 = i * 2 + 1;
           let d: boolean = i < n && n !== i && c === 0;
           return i / 2 + i % 7 + (i + 0.5) + g(i, i);
         }",
    );
}

#[test]
fn accepts_returning_a_void_call() {
    expect_accepted("function a(): void {}\nfunction b(): void { return a(); }");
}

#[test]
fn reports_every_error_in_source_order() {
    let found = errors(
        "function g(n: number): i32 {
           if (n) { n = true; }
           let x: i32 = n;
           return missingPath(x);
         }
         function missingPath(x: i32): i32 { if (x > 0) { return x; } }",
    );
    let lines: Vec<usize> = found.iter().map(|error| error.line).collect();
    assert_eq!(lines, [2, 2, 3, 6]);
}

#[test]
fn one_mistake_is_reported_once() {
    // The bad `+` must not also complain about the assignment or the condition.
    expect_error(
        "if (n + b > 0) {}",
        "operator `+` needs numbers, found `number` and `boolean`",
    );
    // A variable whose initial value is wrong still has its declared type.
    expect_error(
        "let x: i32 = true;\ni = x;",
        "expected `i32`, found `boolean`",
    );
}

#[test]
fn strings() {
    let source = |body: &str| {
        format!("function g(s: string, n: number, i: i32, b: boolean): void {{ {body} }}")
    };
    let cases = [
        (
            "if (s) {}",
            "a condition must be a `boolean`, found `string`",
        ),
        ("n = s;", "expected `number`, found `string`"),
        ("s = n;", "expected `string`, found `number`"),
        ("n += s;", "expected `number`, found `string`"),
        (
            "s = s - s;",
            "operator `-` needs numbers, found `string` and `string`",
        ),
        (
            "b = s < s;",
            "operator `<` needs numbers, found `string` and `string`",
        ),
        ("b = s === n;", "cannot compare `string` with `number`"),
        ("s = -s;", "operator `-` needs a number, found `string`"),
        (
            "s -= s;",
            "`s` is a `string`, so it can only be assigned with `=` or `+=`",
        ),
        (
            "n = n.length;",
            "property `length` does not exist on `number`",
        ),
        ("s = n[0];", "`number` cannot be indexed"),
        ("s = s[s];", "an index must be a number, found `string`"),
        ("s = s.slice(s);", "expected `number`, found `string`"),
        (
            "s = s.slice(1, 2, 3);",
            "`slice` expects at most 2 arguments, found 3",
        ),
        (
            "s = s.trim();",
            "method `trim` is not supported on `string`",
        ),
        (
            "n.toFixed(2);",
            "method `toFixed` is not supported on `number`",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
    expect_accepted(&source(
        "s = s + n + i + b; s += 1; s += b; s = `${n}${i}${b}${s}`; s = n + \"\"; \
         b = s === s && s !== \"x\"; i = s.length; n = s.length / 2; s = s[i] + s[0] + s.slice(n, i);",
    ));
}

#[test]
fn string_help_texts() {
    let help = |body: &str| {
        errors(&format!(
            "function g(s: string, n: number): void {{ {body} }}"
        ))[0]
            .help
            .clone()
            .unwrap()
    };
    assert_eq!(
        help("if (s) {}"),
        "compare explicitly, for example `s !== \"\"`"
    );
    assert_eq!(help("s = n;"), "use a template literal: `${...}`");
}

#[test]
fn arrays() {
    let source = |body: &str| {
        format!(
            "function g(a: number[], i: i32[], s: string, n: number, k: i32, b: boolean): void {{ {body} }}"
        )
    };
    let cases = [
        ("a = i;", "expected `number[]`, found `i32[]`"),
        ("i = [n];", "expected `i32`, found `number`"),
        (
            "i = [1.5];",
            "`1.5` is not a whole number, so it cannot be an `i32`",
        ),
        ("a = [1, b];", "expected `number`, found `boolean`"),
        (
            "n = [].length;",
            "cannot tell the element type of an empty array",
        ),
        ("a.push(b);", "expected `number`, found `boolean`"),
        ("a.push();", "`push` expects 1 argument, found 0"),
        ("a.push(1, 2);", "`push` expects 1 argument, found 2"),
        ("n = a.pop(1);", "`pop` expects 0 arguments, found 1"),
        ("a.map(n);", "method `map` is not supported on `number[]`"),
        ("n = a[s];", "an index must be a number, found `string`"),
        ("a[b] = 1;", "an index must be a number, found `boolean`"),
        ("a[0] = s;", "expected `number`, found `string`"),
        ("i[0] += n;", "expected `i32`, found `number`"),
        (
            "i[0] /= 2;",
            "`/=` produces a `number`, which cannot be stored in an `i32` element",
        ),
        ("s[0] = s;", "strings cannot be changed"),
        ("n[0] = 1;", "`number` cannot be indexed"),
        (
            "if (a) {}",
            "a condition must be a `boolean`, found `number[]`",
        ),
        ("b = a === a;", "comparing arrays is not supported yet"),
        ("b = a === i;", "comparing arrays is not supported yet"),
        ("s = s + a;", "cannot turn `number[]` into text"),
        ("s += a;", "cannot turn `number[]` into text"),
        ("s = `${a}`;", "cannot turn `number[]` into text"),
        (
            "n = a + 1;",
            "operator `+` needs numbers, found `number[]` and `number`",
        ),
        (
            "a += 1;",
            "`a` is a `number[]`, so it can only be assigned with `=`",
        ),
        (
            "for (const c of s) {}",
            "`for ... of` works on arrays, found `string`",
        ),
        (
            "for (const x of a) { s = x; }",
            "expected `string`, found `number`",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
    expect_accepted(&source(
        "a = []; a = [n, k]; i = [1, k]; a.push(k); n = a.pop() + i.pop() + a[k] + a[n]; \
         a[0] += k; i[k]++; k = a.length + i.push(2); for (let x of i) { x += 1; n += x; } \
         let g: string[][] = [[], [s]]; g[0].push(s); s = g[1][0] + g[0].length;",
    ));
}

#[test]
fn exports_cannot_pass_arrays() {
    for signature in ["(a: number[]): void {}", "(): string[] { return []; }"] {
        let found = errors(&format!("export function g{signature}"));
        assert_eq!(
            found[0].message,
            "exported function `g` cannot take or return an array"
        );
    }
    expect_accepted("function g(a: number[]): number[] { return a; }");
}

#[test]
fn points_at_the_offending_expression() {
    let error = &errors("function g(n: number): void {\n  if (n) {}\n}")[0];
    assert_eq!((error.line, error.column), (2, 7));
    assert_eq!(
        error.help.as_deref(),
        Some("compare explicitly, for example `n !== 0`")
    );
}
