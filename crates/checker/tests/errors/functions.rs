//! Calls, returns and how errors are reported.

use super::errors;
use super::expect_accepted;
use super::expect_error;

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
        // A `break label` from a loop inside leaves the loop that has the label.
        "a: while (true) { for (;;) { if (b) { break a; } } }",
        "a: for (;;) { while (true) { for (const x of [1]) { break a; } } }",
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
        // `break` and `continue` to a label that is not this loop's leave nothing.
        "while (true) { a: for (;;) { if (b) { break a; } } }",
        "a: for (let i: i32 = 0; i < 2; i++) { while (true) { continue a; } } return 1;",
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
    assert_eq!(lines, [2, 3, 6]);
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
fn points_at_the_offending_expression() {
    let error = &errors("function g(n: number): void {\n  n = true;\n}")[0];
    assert_eq!((error.line, error.column), (2, 7));
}

#[test]
fn default_values_are_checked() {
    let source = |body: &str| {
        format!(
            "function g(a: i32, b: i32 = 2, c: string = \"c\"): void {{}} \
             class C {{ constructor(a: i32 = 1) {{}} m(b: string = \"\"): void {{}} }} \
             function f(c: C, h: (a: i32) => void): void {{ {body} }}"
        )
    };
    for (body, message) in [
        ("g();", "`g` expects 1 to 3 arguments, found 0"),
        ("g(1, 2, \"\", 4);", "`g` expects 1 to 3 arguments, found 4"),
        ("g(1, \"\");", "expected `i32`, found `string`"),
        ("new C(1, 2);", "`C` expects 0 to 1 arguments, found 2"),
        ("c.m(1);", "expected `string`, found `number`"),
        // A function type says nothing of default values.
        ("h();", "`h` expects 1 argument, found 0"),
        (
            "const k: (a: i32) => void = g;",
            "expected `(i32) => void`, found `(i32, i32, string) => void`",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
    expect_accepted(&source(
        "g(1); g(1, 2); g(1, 2, \"\"); new C(); c.m(); h(1);",
    ));
    // A wrong default is reported once, however many calls leave it out.
    let wrong = "function g(a: i32 = \"x\"): void {} function f(): void { g(); g(); }";
    assert_eq!(errors(wrong).len(), 1);
}

#[test]
fn throwing_ends_a_path() {
    expect_accepted(
        "function f(n: i32 | null): i32 { if (n === null) { throw new Error(\"x\"); } return n; } \
         function g(n: i32): i32 { if (n > 0) { return n; } throw new RangeError(`bad ${n}`); } \
         function h(): i32 { throw new TypeError(); }",
    );
    let found = errors("function f(n: i32): void { throw new Error(n); }");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].message, "expected `string`, found `i32`");
    // As in `rustc`, a path that may not throw still needs a `return`.
    let found = errors("function f(n: i32): i32 { if (n > 0) { throw new Error(); } }");
    assert_eq!(found.len(), 1);
}

#[test]
fn a_rest_may_follow_defaults() {
    expect_accepted(
        "function sum(base: number = 10, mid?: number, ...more: number[]): number { return base + more.length; }\n\
         function f(): number { return sum() + sum(1) + sum(1, 2) + sum(1, 2, 3, 4); }",
    );
    let found: Vec<String> = errors(
        "function g(a: number, b: number = 1, ...r: number[]): number { return a; }\n\
         function f(): number { return g(); }",
    )
    .into_iter()
    .map(|e| e.message)
    .collect();
    assert_eq!(found, ["`g` expects at least 1 argument, found 0"]);
}

#[test]
fn the_depth_of_flat_is_written_out() {
    expect_accepted(
        "function f(a: number[][][]): number { return a.flat(2).length + a.flat(Infinity).length + a.flat(0).length + a.flat(1).length; }",
    );
    let found: Vec<String> =
        errors("function f(a: number[][][], d: number): number { return a.flat(d).length + a.flat(-1).length + a.flat(1.5).length; }")
            .into_iter()
            .map(|e| e.message)
            .collect();
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found[0].contains("depth of `flat`"), "{found:?}");
}

#[test]
fn array_from_takes_a_function() {
    expect_accepted(
        "function f(m: Map<string, number>, s: Set<number>): string[] {\n\
           const a: number[] = Array.from(s, (x) => x + 1);\n\
           return Array.from(m, ([k, v]) => `${k}${v}${a.length}`);\n\
         }",
    );
    let found: Vec<String> =
        errors("function f(s: Set<number>): string[] { return Array.from(s, (x) => x + 1); }")
            .into_iter()
            .map(|e| e.message)
            .collect();
    assert_eq!(found.len(), 1, "{found:?}");
}
