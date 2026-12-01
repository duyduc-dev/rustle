//! Objects and classes.

use super::SHAPES;
use super::class_errors;
use super::errors;
use super::expect_accepted;
use super::expect_object_error;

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
        "exported function `g` cannot take or return an object, a function, a union, or an array of anything but numbers, booleans and strings"
    );
}
