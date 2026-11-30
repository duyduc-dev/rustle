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
        ("a.sort();", "method `sort` is not supported on `number[]`"),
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
            "exported function `g` cannot take or return an array, an object, a function, a union or `null`"
        );
    }
    expect_accepted("function g(a: number[]): number[] { return a; }");
}

const SHAPES: &str = "
interface Point { x: number; readonly id: i32; }
interface Other { x: number; id: i32; }
class Box1 {
  private secret: i32 = 0;
  readonly size: i32;
  done: boolean = false;
  constructor(size: i32) { this.size = size; }
  private hidden(): void {}
  log(): void {}
  peek(other: Box1): i32 { other.hidden(); return other.secret; }
}
";

fn expect_object_error(body: &str, message: &str) {
    let source = format!(
        "{SHAPES}function g(p: Point, o: Other, b: Box1, n: number, i: i32): void {{ {body} }}"
    );
    let found = errors(&source);
    let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(messages, [message], "{body}");
}

#[test]
fn objects_match_by_name() {
    expect_object_error("p = o;", "expected `Point`, found `Other`");
    expect_object_error(
        "let c: boolean = p === o;",
        "cannot compare `Point` with `Other`",
    );
    expect_object_error("let c: Point = b;", "expected `Point`, found `Box1`");
}

#[test]
fn object_literals_must_be_complete_and_exact() {
    expect_object_error("p = { x: 1 };", "this `Point` is missing `id`");
    expect_object_error("p = {};", "this `Point` is missing `x`, `id`");
    expect_object_error("p = { x: 1, id: 1, y: 2 };", "`Point` has no property `y`");
    expect_object_error("p = { x: 1, x: 2, id: 1 };", "property `x` is given twice");
    expect_object_error(
        "p = { x: true, id: 1 };",
        "expected `number`, found `boolean`",
    );
    expect_object_error("p = { x: 1, id: n };", "expected `i32`, found `number`");
    expect_object_error("n = { x: 1 };", "expected `number`, found an object");
    expect_object_error("n = { x: 1 }.x;", "cannot tell what type this object is");
    expect_object_error(
        "b = { x: 1 };",
        "`Box1` is a class: create it with `new Box1(...)`",
    );
}

#[test]
fn members_are_checked() {
    expect_object_error("n = p.y;", "property `y` does not exist on `Point`");
    expect_object_error("p.y = 1;", "property `y` does not exist on `Point`");
    expect_object_error("n.x = 1;", "property `x` does not exist on `number`");
    expect_object_error("p.id = 1;", "`id` is readonly");
    expect_object_error("b.size++;", "`size` is readonly");
    expect_object_error("n = b.secret;", "`secret` is private to `Box1`");
    expect_object_error("b.secret = 1;", "`secret` is private to `Box1`");
    expect_object_error("b.hidden();", "`hidden` is private to `Box1`");
    expect_object_error("b.missing();", "method `missing` does not exist on `Box1`");
    expect_object_error("b.done();", "`done` is not a method");
    expect_object_error("b.log(1);", "`log` expects 0 arguments, found 1");
    expect_object_error("n = b.log();", "`log` does not return a value");
    expect_object_error(
        "let f: boolean = b.log;",
        "`log` is a method and can only be called",
    );
    expect_object_error("b = new Box1(n);", "expected `i32`, found `number`");
    expect_object_error("b = new Box1();", "`Box1` expects 1 argument, found 0");
    expect_object_error("p.x.y();", "method `y` is not supported on `number`");
    expect_object_error(
        "b.done += true;",
        "field `done` is a `boolean`, so it can only be assigned with `=`",
    );
    expect_object_error(
        "o.id /= 2;",
        "`/=` produces a `number`, which cannot be stored in the `i32` field `id`",
    );
    expect_object_error(
        "if (p) {}",
        "a condition must be a `boolean`, found `Point`",
    );
    expect_object_error("let s: string = `${p}`;", "cannot turn `Point` into text");
}

/// Every message for one class.
fn class_errors(body: &str) -> Vec<String> {
    let source = format!("class C {{ {body} }}\nfunction take(c: C): void {{}}");
    errors(&source).into_iter().map(|e| e.message).collect()
}

#[test]
fn constructors_must_set_every_field_before_using_this() {
    assert_eq!(
        class_errors("a: i32;"),
        ["field `a` needs an initial value, or a constructor that sets it"]
    );
    assert_eq!(
        class_errors("a: i32; b: i32; constructor() { this.a = 1; }"),
        ["field `b` is never set in the constructor"]
    );
    let early = "`this` cannot be used until every field has a value";
    assert_eq!(
        class_errors("a: i32; constructor() { this.go(); this.a = 1; } go(): void {}"),
        [early]
    );
    assert_eq!(
        class_errors("a: i32; constructor() { take(this); this.a = 1; }"),
        [early]
    );
    let read = "field `a` is read before it has a value";
    assert_eq!(
        class_errors("a: i32; constructor() { this.a = this.a; }"),
        [read]
    );
    assert_eq!(
        class_errors("a: i32; constructor() { this.a += 1; this.a = 0; }"),
        [read]
    );
    assert_eq!(
        class_errors("a: i32; constructor(x: boolean) { if (x) { this.a = 1; } }"),
        [
            "field `a` must get its first value directly in the constructor, not inside a block, \
          `if` or loop"
        ]
    );
    assert_eq!(
        class_errors("constructor() { return; }"),
        ["`return` is not supported in a constructor"]
    );
    assert_eq!(
        class_errors("a: i32 = true;"),
        ["expected `i32`, found `boolean`"]
    );
}

#[test]
fn methods_are_checked_like_functions() {
    assert_eq!(
        class_errors("go(): i32 {}"),
        ["function `go` does not return a value on every path"]
    );
    assert_eq!(
        class_errors("a: i32 = 0; go(): void { this.a = 1.5; }"),
        ["`1.5` is not a whole number, so it cannot be an `i32`"]
    );
}

#[test]
fn accepts_objects_and_classes() {
    expect_accepted(&format!(
        "{SHAPES}
         interface Node1 {{ next: Node1[]; at: Point; }}
         class C {{
           a: i32 = 1;
           b: i32;
           c: i32;
           readonly d: i32 = 0;
           constructor(x: i32) {{
             const y: i32 = x + this.a;
             this.b = y;
             if (x > 0) {{ this.b += this.a; this.a = 2; }}
             this.c = this.b * 2;
             this.d = 3;
             this.show();
           }}
           show(): void {{ return this.hide(); }}
           private hide(): void {{}}
         }}
         function g(): Node1 {{
           const p: Point = {{ id: 1, x: 2 }};
           const n: Node1 = {{ at: p, next: [] }};
           n.next.push(n);
           n.next[0].at.x += new C(1).b;
           new C(2).show();
           return n;
         }}"
    ));
}

#[test]
fn exports_cannot_pass_objects() {
    let found = errors("interface P { x: i32; }\nexport function g(p: P): void {}");
    assert_eq!(
        found[0].message,
        "exported function `g` cannot take or return an array, an object, a function, a union or `null`"
    );
}

const NULLABLE: &str = "
interface Node { value: i32; next: Node | null; }
class Counter { count: i32 = 0; bump(): void {} }
function maybe(): Node | null { return null; }
";

/// Statements in a function with a nullable variable of each kind.
fn nullable_source(body: &str) -> String {
    format!(
        "{NULLABLE}function g(a: Node | null, b: Node | null, n: number | null, i: i32 | null, \
         s: string | null, list: i32[] | null, c: Counter | null, x: number, q: boolean): void \
         {{ {body} }}"
    )
}

fn expect_null_error(body: &str, message: &str) {
    let found = errors(&nullable_source(body));
    let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(messages, [message], "{body}");
}

#[test]
fn nullable_values_must_be_checked() {
    expect_null_error("x = a.value;", "`a` may be `null`");
    expect_null_error("a.value = 1;", "`a` may be `null`");
    expect_null_error("c.bump();", "`c` may be `null`");
    expect_null_error("x = list[0];", "`list` may be `null`");
    expect_null_error("list[0] = 1;", "`list` may be `null`");
    expect_null_error("x = s.length;", "`s` may be `null`");
    expect_null_error("for (const v of list) {}", "`list` may be `null`");
    expect_null_error("n += 1;", "`n` may be `null`");
    expect_null_error("x = n;", "expected `number`, found `number | null`");
    expect_null_error(
        "x = n + 1;",
        "operator `+` needs numbers, found `number | null` and `number`",
    );
    expect_null_error(
        "let t: string = `${s}`;",
        "cannot turn `string | null` into text",
    );
    expect_null_error(
        "let t: string = \"a\" + s;",
        "cannot turn `string | null` into text",
    );
    expect_null_error(
        "if (a) {}",
        "a condition must be a `boolean`, found `Node | null`",
    );
}

/// Each of these uses a variable where a check no longer, or never, applies.
#[test]
fn narrowing_never_claims_too_much() {
    let message = "`a` may be `null`";
    let cases = [
        // Only the branch that checked.
        "if (a !== null) {} x = a.value;",
        "if (a === null) { x = a.value; }",
        "if (a !== null) {} else { x = a.value; }",
        // Neither side of `||` is certain.
        "if (a !== null || q) { x = a.value; }",
        "if (!(a !== null && q)) { x = a.value; }",
        "if (a === null && q) { return; } x = a.value;",
        // Assigning may bring `null` back.
        "if (a !== null) { a = b; x = a.value; }",
        "if (a !== null) { a = null; x = a.value; }",
        "if (a !== null) { if (q) { a = maybe(); } x = a.value; }",
        "if (a !== null) { { a = b; } x = a.value; }",
        // A loop may come around again.
        "if (a !== null) { while (q) { x = a.value; a = b; } }",
        "if (a !== null) { for (; q; a = b) { x = a.value; } }",
        "if (a !== null) { for (const v of [1]) { x = a.value; a = null; } }",
        "if (a !== null) { while (q) { a = b; } x = a.value; }",
        // A `break` leaves the loop before the condition fails.
        "while (a === null) { if (q) { break; } a = maybe(); } x = a.value;",
        // Not every branch leaves.
        "if (a === null) { if (q) { return; } } x = a.value;",
        // The update of a `for` follows a body that changed the variable.
        "for (let k: Node | null = a; k !== null; x = k.value) { k = b; }",
    ];
    for body in cases {
        let expected = if body.contains("let k") {
            "`k` may be `null`"
        } else {
            message
        };
        expect_null_error(body, expected);
    }
}

#[test]
fn accepts_what_a_check_proves() {
    let cases = [
        "if (a !== null) { x = a.value; }",
        "if (null !== a) { x = a.value; }",
        "if (a === null) {} else { x = a.value; }",
        "if (a === null) { return; } x = a.value;",
        "if (!(a !== null)) { return; } x = a.value;",
        "if (a === null || b === null) { return; } x = a.value + b.value;",
        "if (a !== null && b !== null) { x = a.value + b.value; }",
        "if (a !== null && a.value > 0) {}",
        "if (a === null || a.value > 0) {}",
        "a = { value: 1, next: null }; x = a.value;",
        "if (a === null) { a = { value: 1, next: null }; } x = a.value;",
        "if (q) { a = { value: 1, next: null }; } else { return; } x = a.value;",
        "while (a !== null) { x += a.value; a = a.next; }",
        "while (a === null) { a = maybe(); } x = a.value;",
        "for (let k: Node | null = a; k !== null; k = k.next) { x += k.value; }",
        "while (true) { if (a === null) { break; } x = a.value; a = a.next; }",
        "while (q) { if (a === null) { continue; } x = a.value; }",
        "if (n !== null) { n += 1; n++; x = n; }",
        "if (s !== null) { s += x; x = s.length; }",
        "if (c !== null) { c.bump(); c.count++; }",
        "if (list !== null) { list[0] = 1; for (const v of list) {} }",
        "x = n ?? 0; x = i ?? 0.5; let t: string = s ?? \"none\"; a = a ?? b; x = n ?? i ?? 1;",
        "n = i; i = null; q = a === b && a !== maybe() && n === x && s === \"x\" && i === 1;",
    ];
    for body in cases {
        expect_accepted(&nullable_source(body));
    }
}

#[test]
fn properties_are_not_narrowed() {
    let found = errors(&nullable_source(
        "if (a !== null && a.next !== null) { x = a.next.value; }",
    ));
    assert_eq!(found[0].message, "`a.next` may be `null`");
    assert_eq!(
        found[0].help.as_deref(),
        Some(
            "only variables are narrowed by a check: copy it into one first, `const next: Node | null = ...;`"
        )
    );
}

#[test]
fn null_where_it_cannot_go() {
    expect_null_error("x = null;", "`number` cannot be `null`");
    expect_null_error("q = x === null;", "a `number` is never `null`");
    expect_null_error(
        "q = null === null;",
        "comparing `null` with `null` is always the same",
    );
    expect_null_error(
        "x = x ?? 1;",
        "the left side of `??` is a `number`, which is never `null`",
    );
    expect_null_error("n = s ?? 1;", "expected `string`, found `number`");
    expect_null_error(
        "q = list === list;",
        "comparing arrays is not supported yet",
    );
    expect_null_error(
        "q = n === s;",
        "cannot compare `number | null` with `string | null`",
    );
    expect_null_error(
        "let t: (i32 | null)[] = [1]; let u: i32[] = t;",
        "expected `i32[]`, found `(i32 | null)[]`",
    );
    let found = errors("export function g(x: i32 | null): void {}");
    assert_eq!(
        found[0].message,
        "exported function `g` cannot take or return an array, an object, a function, a union or `null`"
    );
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

/// Wraps statements in a function with a few things closures work on.
fn closure_source(body: &str) -> String {
    format!(
        "class C {{ n: i32; run: () => void; \
           constructor() {{ this.n = 0; this.run = (): void => {{}}; }} m(): void {{}} }}\n\
         function double(x: i32): i32 {{ return x * 2; }}\n\
         function f(n: number, k: i32, a: i32[], c: C): void {{\n{body}\n}}"
    )
}

#[test]
fn closures_are_checked() {
    let cases = [
        ("k();", "`k` is not a function"),
        ("a[0]();", "a `i32` is not a function"),
        ("c.n();", "`n` is not a method"),
        ("double();", "`double` expects 1 argument, found 0"),
        (
            "let g: (x: i32) => i32 = double; g(n);",
            "expected `i32`, found `number`",
        ),
        (
            "let g: (x: number) => i32 = double;",
            "expected `(number) => i32`, found `(i32) => i32`",
        ),
        ("n = double;", "expected `number`, found `(i32) => i32`"),
        (
            "let g: () => void = (): void => { return k; };",
            "this arrow function returns `void`, so `return` cannot have a value",
        ),
        (
            "let g: () => i32 = (): i32 => { if (k > 0) { return k; } };",
            "this arrow function does not return a value on every path",
        ),
        (
            "let g: () => void = (): void => {}; k = g();",
            "this function does not return a value",
        ),
        (
            "let g: (() => void) | null = null; g();",
            "`g` may be `null`",
        ),
        (
            "if (c.run === c.run) {}",
            "cannot compare `() => void` with `() => void`",
        ),
        (
            "let s: string = `${double}`;",
            "cannot turn `(i32) => i32` into text",
        ),
        (
            "let g: () => void = c.m;",
            "`m` is a method and can only be called",
        ),
        ("a.sort();", "method `sort` is not supported on `i32[]`"),
        ("a.map(k);", "`map` needs a function, found `i32`"),
        (
            "a.map((x: number): number => x);",
            "the callback of `map` takes `number`, but the items are `i32`",
        ),
        (
            "a.map((): i32 => 1);",
            "the callback of `map` should take (item) or (item, index)",
        ),
        (
            "a.map((x: i32): void => {});",
            "the callback of `map` must return a value",
        ),
        (
            "a.filter(double);",
            "the callback of `filter` must return a `boolean`",
        ),
        (
            "a.some((x: i32, i: string): boolean => true);",
            "the index of a callback is a number, not `string`",
        ),
        (
            "a.reduce((t: i32, x: i32): i32 => t);",
            "`reduce` expects 2 arguments, found 1",
        ),
        (
            "a.reduce((t: i32, x: i32): number => n, 0);",
            "the callback of `reduce` must return `i32`, like its first parameter",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&closure_source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
    expect_accepted(&closure_source(
        "let total: number = 0; a.forEach((x: i32, i: number): void => { total += x * i; }); \
         const make: () => (() => i32) = (): (() => i32) => (): i32 => k; k = make()(); \
         c.run(); c.run = (): void => { c.n++; }; a = a.map(double).filter((x: i32): boolean => x > 0); \
         let g: ((x: i32) => i32) | null = null; g = double; k = g(k); \
         const all: ((x: i32) => i32)[] = [double, (x: i32): i32 => x]; k = all[0](all.length);",
    ));
}

#[test]
fn closures_and_null() {
    let source =
        |body: &str| format!("function f(x: i32 | null, y: i32 | null): void {{\n{body}\n}}");
    // A closure may assign `x` during any call, so checking it proves nothing.
    let found = errors(&source(
        "const clear: () => void = (): void => { x = null; };\n\
         if (x !== null) { clear(); let n: i32 = x; }",
    ));
    assert_eq!(found[0].message, "expected `i32`, found `i32 | null`");
    assert!(
        found[0]
            .help
            .as_deref()
            .unwrap()
            .contains("an arrow function assigns `x`")
    );
    // `y` never changes, so a check still holds inside a closure made after it.
    expect_accepted(&source(
        "if (y !== null) { const read: () => i32 = (): i32 => y; }",
    ));
    // `x` changes later, so the closure must check for itself.
    let found = errors(&source(
        "if (x !== null) { const read: () => i32 = (): i32 => x; } x = null;",
    ));
    assert_eq!(found[0].message, "expected `i32`, found `i32 | null`");
    expect_accepted(&source(
        "const read: () => i32 = (): i32 => { if (x !== null) { return x; } return 0; }; x = null;",
    ));
}

#[test]
fn this_in_a_constructor_closure() {
    let found = errors(
        "class C { a: i32; f: () => void; \
         constructor() { this.f = (): void => { this.a = 1; }; this.a = 0; } }",
    );
    assert_eq!(
        found[0].message,
        "`this` cannot be used until every field has a value"
    );
}

#[test]
fn exports_cannot_pass_functions() {
    let found = errors("export function g(f: () => void): void {}");
    assert_eq!(
        found[0].message,
        "exported function `g` cannot take or return an array, an object, a function, a union or `null`"
    );
}

/// Wraps statements in a function with a few union variables.
fn union_source(body: &str) -> String {
    format!(
        "interface P {{ v: number | string; }}\n\
         function f(u: number | string, v: number | string | boolean, w: number | string | null, \
         x: i32 | string, n: number, s: string, p: P): void {{\n{body}\n}}"
    )
}

#[test]
fn unions_must_be_narrowed_before_use() {
    let cases = [
        ("n = u;", "expected `number`, found `number | string`"),
        (
            "n = u + 1;",
            "operator `+` needs numbers, found `number | string` and `number`",
        ),
        ("s = s + u;", "cannot turn `number | string` into text"),
        ("s += u;", "cannot turn `number | string` into text"),
        (
            "n = u.length;",
            "property `length` does not exist on `number | string`",
        ),
        (
            "s = u.slice(1);",
            "method `slice` is not supported on `number | string`",
        ),
        ("s = u[0];", "`number | string` cannot be indexed"),
        (
            "if (u) {}",
            "a condition must be a `boolean`, found `number | string`",
        ),
        (
            "if (u === 1) {}",
            "cannot compare `number | string` with `number`",
        ),
        (
            "if (u === u) {}",
            "cannot compare `number | string` with `number | string`",
        ),
        ("u += 1;", "`u` is a `number | string` here"),
        ("u++;", "`u` is a `number | string` here"),
        (
            "p.v += 1;",
            "field `v` is a `number | string`, so it can only be assigned with `=`",
        ),
        (
            "if (typeof p.v === \"string\") { s = p.v; }",
            "expected `string`, found `number | string`",
        ),
        (
            "s = `${w}`;",
            "cannot turn `number | string | null` into text",
        ),
        (
            "if (typeof w !== \"boolean\") {}",
            "`w` is never a `boolean`",
        ),
        (
            "if (typeof n === \"number\") {}",
            "`n` is always a `number`",
        ),
        ("if (typeof n === \"string\") {}", "`n` is never a `string`"),
        ("u = true;", "expected `number | string`, found `boolean`"),
        ("u = null;", "`number | string` cannot be `null`"),
        (
            "u = v;",
            "expected `number | string`, found `number | string | boolean`",
        ),
        (
            "u = w;",
            "expected `number | string`, found `number | string | null`",
        ),
        ("x = n;", "expected `i32 | string`, found `number`"),
        ("x = 1.5;", "expected `i32 | string`, found `number`"),
        (
            "s = `${w ?? true}`;",
            "expected `number | string`, found `boolean`",
        ),
        // Only one branch checked, so nothing is known afterwards.
        (
            "if (typeof u === \"string\") {} s = u;",
            "expected `string`, found `number | string`",
        ),
        // A loop may come around after the assignment.
        (
            "u = s; while (n < 3) { s = u; u = 1; }",
            "expected `string`, found `number | string`",
        ),
        (
            "if (typeof u === \"string\" || n > 0) { s = u; }",
            "expected `string`, found `number | string`",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&union_source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
}

#[test]
fn unions_are_narrowed() {
    expect_accepted(&union_source(
        "if (typeof u === \"string\") { s = u; n = u.length; } else { n = u; }",
    ));
    expect_accepted(&union_source(
        "if (typeof u !== \"number\") { return; } n = u * 2; u += 1; u++;",
    ));
    // Assigning narrows too.
    expect_accepted(&union_source("u = s; n = u.length; u = n; n = u + 1;"));
    expect_accepted(&union_source(
        "if (typeof v !== \"boolean\") { u = v; if (typeof v === \"number\") { n = v; } }",
    ));
    expect_accepted(&union_source(
        "if (w === null) { return; } u = w; if (typeof w === \"string\") { s = w; } else { n = w; }",
    ));
    expect_accepted(&union_source(
        "if (typeof u === \"string\" && u.length > 1) { s = u; } \
         if (typeof u !== \"string\" || u.length > 1) {} else { s = u; }",
    ));
    expect_accepted(&union_source(
        "while (typeof u !== \"string\") { u = `${u}`; } s = u;",
    ));
    // Into bigger unions, and in templates.
    expect_accepted(&union_source(
        "v = u; w = u; w = x; u = x; v = n; w = null; s = `${u} ${v} ${w ?? x}`;",
    ));
    expect_accepted(&union_source(
        "u = w ?? s; v = w ?? false; const k: number | string = n; w = u; x = 3; x = -4;",
    ));
}

#[test]
fn exports_cannot_pass_unions() {
    let found = errors("export function g(u: number | string): void {}");
    assert_eq!(
        found[0].message,
        "exported function `g` cannot take or return an array, an object, a function, a union or `null`"
    );
}

/// Wraps statements in a function with a few object unions.
fn tagged_source(body: &str) -> String {
    format!(
        "interface C {{ kind: \"c\"; r: number; id: number; both: i32; }}\n\
         interface S {{ kind: \"s\"; side: number; id: string; both: i32; }}\n\
         interface T {{ kind: \"t\"; base: number; both: i32; }}\n\
         type Sh = C | S | T;\n\
         function f(a: Sh, b: Sh, c: C, m: Sh | null, n: number, k: i32, word: string): void {{\n\
         {body}\n}}"
    )
}

#[test]
fn object_unions_are_checked() {
    let cases = [
        ("n = a.r;", "property `r` does not exist on `C | S | T`"),
        ("n = a.id;", "property `id` does not exist on `C | S | T`"),
        ("a.both = 1;", "`both` of a `C | S | T` cannot be assigned"),
        ("a.kind = \"c\";", "`kind` cannot be changed"),
        ("c.kind = \"c\";", "`kind` cannot be changed"),
        ("if (a.kind === \"x\") {}", "`a.kind` is never \"x\""),
        ("c = a;", "expected `C`, found `C | S | T`"),
        (
            "if (a === b) {}",
            "cannot compare `C | S | T` with `C | S | T`",
        ),
        (
            "if (a) {}",
            "a condition must be a `boolean`, found `C | S | T`",
        ),
        ("word = `${a}`;", "cannot turn `C | S | T` into text"),
        ("if (m.kind === \"c\") {}", "`m` may be `null`"),
        (
            "a = { r: 1, id: 2, both: 3 };",
            "this object needs a `kind` to say which of `C | S | T` it is",
        ),
        (
            "a = { kind: word, r: 1, id: 2, both: 3 };",
            "the `kind` here must be written as \"c\" or \"s\" or \"t\"",
        ),
        (
            "c = { r: 1, id: 2, both: 3 };",
            "this `C` is missing `kind`",
        ),
        (
            "c = { kind: \"s\", r: 1, id: 2, both: 3 };",
            "the `kind` of a `C` is always \"c\"",
        ),
        (
            "switch (c.kind) { case \"c\": break; }",
            "`c` is always a `C`, so there is nothing to `switch` on",
        ),
        (
            "switch (m.kind) { case \"c\": break; }",
            "`m` may be `null`",
        ),
        (
            "switch (a.kind) { case \"z\": break; }",
            "`a.kind` is never \"z\"",
        ),
        (
            "switch (a.kind) { case \"c\": break; case \"c\": break; }",
            "\"c\" has a `case` already",
        ),
        (
            "switch (a.kind) { case \"c\": n = 1; case \"s\": break; }",
            "this `case` runs into the next one",
        ),
        (
            "switch (a.kind) { case \"c\": n = a.side; break; }",
            "property `side` does not exist on `C`",
        ),
        // A case that breaks out proves nothing about what follows.
        (
            "switch (a.kind) { case \"c\": break; case \"s\": return; } const r: S | T = a;",
            "expected `S | T`, found `C | S | T`",
        ),
        // Nor does one that assigns the variable.
        (
            "switch (a.kind) { case \"c\": a = b; return; } const r: S | T = a;",
            "expected `S | T`, found `C | S | T`",
        ),
        (
            "if (a.kind === \"c\") {} c = a;",
            "expected `C`, found `C | S | T`",
        ),
        (
            "if (a.kind === \"c\" || n > 0) { c = a; }",
            "expected `C`, found `C | S | T`",
        ),
        (
            "a = c; while (n < 3) { c = a; a = b; }",
            "expected `C`, found `C | S | T`",
        ),
    ];
    for (body, message) in cases {
        let found = errors(&tagged_source(body));
        let messages: Vec<&str> = found.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(messages, [message], "{body}");
    }
}

#[test]
fn object_unions_are_narrowed() {
    expect_accepted(&tagged_source(
        "if (a.kind === \"c\") { n = a.r + a.id; c = a; } else { const rest: S | T = a; }",
    ));
    expect_accepted(&tagged_source(
        "if (a.kind !== \"s\") { return; } word = a.id; n = a.side;",
    ));
    expect_accepted(&tagged_source(
        "if (a.kind === \"c\" || a.kind === \"t\") { const x: C | T = a; } \
         k = a.both; word = a.kind;",
    ));
    expect_accepted(&tagged_source("a = c; n = a.r; a = b; k = a.both;"));
    expect_accepted(&tagged_source(
        "if (m !== null && m.kind === \"c\" && m.r > 0) { c = m; } a = m ?? c;",
    ));
    expect_accepted(&tagged_source(
        "switch (a.kind) { case \"c\": n = a.r; break; case \"s\": case \"t\": { const x: S | T = a; } }",
    ));
    expect_accepted(&tagged_source(
        "switch (a.kind) { case \"c\": return; case \"s\": return; } n = a.base;",
    ));
    expect_accepted(&tagged_source(
        "switch (a.kind) { case \"c\": break; default: const x: S | T = a; }",
    ));
}

#[test]
fn a_switch_must_cover_every_kind_to_return_always() {
    let types = "interface C { kind: \"c\"; } interface S { kind: \"s\"; } type Sh = C | S;";
    expect_accepted(&format!(
        "{types} function f(a: Sh): number {{ switch (a.kind) {{ case \"c\": return 1; \
         case \"s\": return 2; }} }}"
    ));
    expect_accepted(&format!(
        "{types} function f(a: Sh): number {{ switch (a.kind) {{ case \"c\": return 1; \
         default: return 2; }} }}"
    ));
    let found = errors(&format!(
        "{types} function f(a: Sh): number {{ switch (a.kind) {{ case \"c\": return 1; }} }}"
    ));
    assert_eq!(
        found[0].message,
        "function `f` does not return a value on every path"
    );
    assert_eq!(
        found[0].help.as_deref(),
        Some("the `switch` has no `case` for \"s\": add it, or a `return` after the `switch`")
    );
    // A `break` leaves the `switch` without returning.
    let found = errors(&format!(
        "{types} function f(a: Sh, b: boolean): number {{ switch (a.kind) {{ \
         case \"c\": if (b) {{ break; }} return 1; case \"s\": return 2; }} }}"
    ));
    assert_eq!(found.len(), 1);
}

/// Wraps statements in a function that has an element, and expects exactly one
/// error with this message.
fn expect_page_error(body: &str, message: &str) {
    let source = format!(
        "function f(e: HTMLElement, m: HTMLElement | null, s: string): void {{\n{body}\n}}\n\
         function log(): void {{}}"
    );
    let messages: Vec<String> = errors(&source).into_iter().map(|e| e.message).collect();
    assert_eq!(messages, [message], "source:\n{source}");
}

#[test]
fn page_operations_check_their_values() {
    expect_page_error("e.textContent = 1;", "expected `string`, found `number`");
    expect_page_error("e.textContent = null;", "`string` cannot be `null`");
    expect_page_error(
        "e.textContent -= s;",
        "field `textContent` is a `string`, so it can only be assigned with `=` or `+=`",
    );
    expect_page_error(
        "e.appendChild(s);",
        "expected `HTMLElement`, found `string`",
    );
    expect_page_error(
        "e.appendChild(m);",
        "expected `HTMLElement`, found `HTMLElement | null`",
    );
    expect_page_error(
        "e.appendChild();",
        "`appendChild` expects 1 argument, found 0",
    );
    expect_page_error(
        "document.createElement(1);",
        "expected `string`, found `number`",
    );
    expect_page_error("m.textContent = s;", "`m` may be `null`");
    expect_page_error(
        "const found: HTMLElement = document.getElementById(s);",
        "expected `HTMLElement`, found `HTMLElement | null`",
    );
}

#[test]
fn only_part_of_an_element_is_supported() {
    expect_page_error(
        "e.focus();",
        "method `focus` is not supported on `HTMLElement`",
    );
    expect_page_error(
        "const x: string = e.title;",
        "property `title` is not supported on `HTMLElement`",
    );
    expect_page_error(
        "e.title = s;",
        "property `title` cannot be assigned on `HTMLElement`",
    );
    expect_page_error(
        "if (e) {}",
        "a condition must be a `boolean`, found `HTMLElement`",
    );
    expect_page_error(
        "const t: string = `${e}`;",
        "cannot turn `HTMLElement` into text",
    );
    expect_page_error(
        "const b: boolean = e === s;",
        "cannot compare `HTMLElement` with `string`",
    );
}

#[test]
fn only_inputs_have_a_value() {
    expect_page_error(
        "const v: string = e.value;",
        "property `value` is not supported on `HTMLElement`",
    );
    expect_page_error(
        "e.checked = true;",
        "property `checked` cannot be assigned on `HTMLElement`",
    );
    // As in TS, only a tag written in place gives an input.
    expect_page_error(
        "const i: HTMLInputElement = document.createElement(s);",
        "expected `HTMLInputElement`, found `HTMLElement`",
    );
    expect_page_error(
        "const i: HTMLInputElement = e;",
        "expected `HTMLInputElement`, found `HTMLElement`",
    );
    // An input seen as an element has lost what only inputs have.
    expect_page_error(
        "const x: HTMLElement = document.createElement(\"input\"); x.value = s;",
        "property `value` cannot be assigned on `HTMLElement`",
    );
    // An array of inputs is not an array of elements: either could be added to.
    expect_page_error(
        "const a: HTMLInputElement[] = []; const b: HTMLElement[] = a;",
        "expected `HTMLElement[]`, found `HTMLInputElement[]`",
    );
}

#[test]
fn input_properties_have_types() {
    let input = "const i: HTMLInputElement = document.createElement(\"input\");";
    expect_page_error(
        &format!("{input} i.value = 1;"),
        "expected `string`, found `number`",
    );
    expect_page_error(
        &format!("{input} i.checked = s;"),
        "expected `boolean`, found `string`",
    );
    expect_page_error(
        &format!("{input} i.checked += true;"),
        "field `checked` is a `boolean`, so it can only be assigned with `=`",
    );
}

#[test]
fn attributes_may_be_missing() {
    expect_page_error(
        "const a: string = e.getAttribute(s);",
        "expected `string`, found `string | null`",
    );
    expect_page_error(
        "e.setAttribute(s);",
        "`setAttribute` expects 2 arguments, found 1",
    );
    expect_page_error("e.setAttribute(s, 1);", "expected `string`, found `number`");
    expect_page_error("e.remove(e);", "`remove` expects 0 arguments, found 1");
}

#[test]
fn listeners_are_arrows_for_known_events() {
    for body in [
        "e.addEventListener(\"focus\", (): void => {});",
        "e.addEventListener(s, (): void => {});",
    ] {
        expect_page_error(body, "this event is not supported");
    }
    // JS would add a function only once, however often it is passed.
    expect_page_error(
        "e.addEventListener(\"click\", log);",
        "a listener must be an arrow function written here",
    );
    expect_page_error(
        "e.addEventListener(\"click\", (): i32 => { return 1; });",
        "expected `() => void`, found `() => i32`",
    );
    expect_page_error(
        "e.addEventListener(\"click\");",
        "`addEventListener` expects 2 arguments, found 1",
    );
    expect_page_error(
        "e.addEventListener(\"click\", (k: KeyboardEvent): void => {});",
        "only a `keydown` listener can receive the event",
    );
    expect_page_error(
        "e.addEventListener(\"keydown\", (k: string): void => {});",
        "expected `(KeyboardEvent) => void`, found `(string) => void`",
    );
    expect_page_error(
        "e.addEventListener(\"keydown\", (k: KeyboardEvent): void => { const c: string = k.code; });",
        "property `code` is not supported on `KeyboardEvent`",
    );
}

#[test]
fn exports_cannot_pass_elements() {
    let messages: Vec<String> = errors("export function f(e: HTMLElement): void {}")
        .into_iter()
        .map(|e| e.message)
        .collect();
    assert_eq!(
        messages,
        [
            "exported function `f` cannot take or return an array, an object, a function, a union \
          or `null`"
        ]
    );
}

#[test]
fn elements_are_ordinary_values() {
    expect_accepted(
        "interface Row { label: HTMLElement; extra: HTMLElement | null; }\n\
         function pick(a: HTMLElement, b: HTMLElement | null): HTMLElement { return b ?? a; }\n\
         function same(a: HTMLElement, b: HTMLElement | null): boolean { return a === b; }\n\
         function f(): void {\n\
           const e: HTMLElement = document.createElement(\"p\");\n\
           const rows: Row[] = [{ label: e, extra: null }];\n\
           const found: HTMLElement | null = document.getElementById(\"a\");\n\
           if (found !== null) { found.appendChild(pick(rows[0].label, found)); }\n\
           for (const row of rows) { row.label.textContent += 1; }\n\
           e.addEventListener(\"click\", (): void => { e.textContent = \"x\"; });\n\
           return document.createElement(\"i\").appendChild(e);\n\
         }",
    );
}

#[test]
fn inputs_are_elements_too() {
    expect_accepted(
        "interface Entry { box: HTMLInputElement; any: HTMLElement | null; }\n\
         function show(e: HTMLElement): void { e.remove(); }\n\
         function pick(i: HTMLInputElement | null): HTMLElement | null { return i; }\n\
         function f(): void {\n\
           const i: HTMLInputElement = document.createElement(\"input\");\n\
           let e: HTMLElement = i;\n\
           let m: HTMLElement | null = i;\n\
           m = pick(i);\n\
           show(i);\n\
           e.appendChild(i);\n\
           const all: HTMLElement[] = [i, e];\n\
           const fields: Entry[] = [{ box: i, any: i }];\n\
           const same: boolean = i === e && e === i && m === i && i !== m;\n\
           const found: HTMLElement = m ?? i;\n\
           const spare: HTMLInputElement | null = i;\n\
           const mixed: HTMLElement = spare ?? e;\n\
           const maybe: HTMLElement | null = spare ?? m;\n\
           const other: HTMLElement | null = m ?? spare;\n\
           i.value += 1;\n\
           i.checked = !i.checked;\n\
           i.className += \" on\";\n\
           const type: string = i.getAttribute(\"type\") ?? \"text\";\n\
           i.addEventListener(\"keydown\", (event: KeyboardEvent): void => {\n\
             if (event.key === \"Enter\") { show(i); }\n\
           });\n\
           i.addEventListener(\"change\", (): void => {});\n\
         }",
    );
}
