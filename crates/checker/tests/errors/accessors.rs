//! Getters and setters.

use super::errors;
use super::expect_accepted;

const CLASS: &str = "class C { x: i32 = 0; get g(): i32 { return this.x; } set s(v: i32) { this.x = v; } \
                     private get p(): i32 { return 1; } get v(): i32 { return 1; } private set v(n: i32) {} \
                     get both(): i32 { return this.x; } set both(n: i32) { this.x = n; } \
                     get run(): () => void { return (): void => {}; } }\n";

fn messages(source: &str) -> Vec<String> {
    errors(source).into_iter().map(|e| e.message).collect()
}

#[test]
fn accessors_are_checked() {
    for (body, message) in [
        ("const n: i32 = c.s;", "`s` has only a setter"),
        ("c.g = 1;", "`g` has only a getter"),
        ("c.g++;", "`g` has only a getter"),
        ("c.s += 1;", "`s` has only a setter"),
        ("const n: i32 = c.p;", "`p` is private to `C`"),
        ("c.v = 1;", "`v` is private to `C`"),
        ("c.both = \"a\";", "expected `i32`, found `string`"),
        ("c.both /= 2;", "expected `i32`, found `number`"),
        (
            "new C().both += 1;",
            "`both` can only be updated through a variable",
        ),
        ("const s: string = c.g;", "expected `string`, found `i32`"),
    ] {
        let source = format!("{CLASS}function f(c: C): void {{ {body} }}");
        assert_eq!(messages(&source), [message], "{body}");
    }
    expect_accepted(&format!(
        "{CLASS}function f(c: C, n: C | null): i32 {{ c.both = 1; c.both += c.g + c.v; c.both++; c.s = 2; \
         c.run(); const {{ g }}: C = c; return g + (n?.g ?? 0) + new C().both; }}"
    ));
}

#[test]
fn a_constructor_waits_for_its_fields() {
    let message = "`this` cannot be used until every field has a value";
    for body in [
        "this.a = 1; this.y = 2;",
        "const z: i32 = this.a; this.y = z;",
    ] {
        let source = format!(
            "class D {{ y: i32; constructor() {{ {body} }} get a(): i32 {{ return 1; }} set a(v: i32) {{}} }}"
        );
        assert_eq!(messages(&source), [message], "{body}");
    }
    expect_accepted(
        "class D { y: i32; constructor() { this.y = 2; this.a = this.a + 1; } \
         get a(): i32 { return this.y; } set a(v: i32) { this.y = v; } }",
    );
}
