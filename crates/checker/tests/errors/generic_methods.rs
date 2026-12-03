//! Methods with type parameters of their own.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "class Box<T> {{\n\
           value: T;\n\
           constructor(value: T) {{ this.value = value; }}\n\
           map<U>(f: (x: T) => U): Box<U> {{ return new Box<U>(f(this.value)); }}\n\
           pair<U>(other: U): [T, U] {{ return [this.value, other]; }}\n\
           again<U>(other: U): Box<U> {{ return this.map((x: T): U => other); }}\n\
         }}\n\
         class Util {{\n\
           same<A>(x: A): A {{ return x; }}\n\
           first<A>(items: A[]): A | null {{ return items.length > 0 ? items[0] : null; }}\n\
           make<U>(): U[] {{ return []; }}\n\
           private hidden<A>(x: A): A {{ return x; }}\n\
           use(): number {{ return this.hidden(1); }}\n\
         }}\n\
         function f(n: number, t: string, b: Box<number>, u: Util): void {{ {body} }}"
    )
}

#[test]
fn generic_methods_are_accepted() {
    expect_accepted(&source(
        "const s: Box<string> = b.map((x: number): string => `${x}`); \
         const p = b.pair(t); const q: number = p[0] + p[1].length; \
         const a: string = u.same(t); const c: number | null = u.first([1, 2]); \
         const w: string[] = u.make<string>(); const v = b.map<string>((x: number): string => t); \
         const d = u.same(u.same(n)); const e: Box<number> = b.again(n); \
         const h = b.map((x: number): number => x).map((y: number): string => `${y}`);",
    ));
}

#[test]
fn generic_methods_are_checked() {
    for (body, message) in [
        (
            "const s: string = u.same(n);",
            "expected `string`, found `number`",
        ),
        ("const x = u.make();", "cannot tell the type `U` of `make`"),
        (
            "const x = u.same<number, string>(1);",
            "`same` expects 1 type argument, found 2",
        ),
        (
            "const x = u.same<string>(n);",
            "expected `string`, found `number`",
        ),
        ("const x = u.use<number>();", "`use` has no type parameters"),
        (
            "const x = n.toString<number>();",
            "`toString` has no type parameters",
        ),
        (
            "const x = u.same(1, 2);",
            "`same` expects 1 argument, found 2",
        ),
        ("const x = u.hidden(1);", "`hidden` is private to `Util`"),
        (
            "const x = b.map(n);",
            "expected `(number) => U`, found `number`",
        ),
    ] {
        let messages: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, [message], "body: {body}");
    }
}
