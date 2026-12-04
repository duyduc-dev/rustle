//! Regular expressions.

use super::{expect_accepted, expect_error};

#[test]
fn what_regular_expressions_cannot_do_yet() {
    for (body, message) in [
        (
            "const s: string = \"a\"; const x = s.replace(/a/g, (m) => 1);",
            "expected `string`, found `number`",
        ),
        (
            "const s: string = \"a\"; const x = s.replace(/a/g, (m: number) => \"\");",
            "expected `(string) => string`, found `(number) => string`",
        ),
        (
            "const r = /a/; const x = r.compile();",
            "method `compile` is not supported on `RegExp`",
        ),
        (
            "const r = /a/g; const x: number = r.exec(\"a\");",
            "expected `number`, found `string[] | null`",
        ),
        (
            "const r = /a/; const x = r.exec(5);",
            "expected `string`, found `number`",
        ),
        (
            "const s: string = \"a\"; const x = s.matchAll(/a/);",
            "`matchAll` needs a regular expression with the `g` flag",
        ),
        (
            "const s: string = \"a\"; const x = s.matchAll(\"a\");",
            "expected `RegExp`, found `string`",
        ),
        (
            "const r = /a/; const x = r.lastIndex;",
            "property `lastIndex` does not exist on `RegExp`",
        ),
        (
            "const s: string = \"a\"; const g = (m: string): string => m; const x = s.replace(/a/, g);",
            "expected `string`, found `(string) => string`",
        ),
        (
            "const s: string = \"a\"; const x: number = s.match(/a/);",
            "expected `number`, found `string[] | null`",
        ),
        (
            "const r = /a/; const x: boolean = r.test(5);",
            "expected `string`, found `number`",
        ),
        (
            "const r = /a/; const x: number = r.test(\"a\");",
            "expected `number`, found `boolean`",
        ),
        (
            "const r = /a/; const q = /a/; const x = r === q;",
            "cannot compare `RegExp` with `RegExp`",
        ),
        (
            "const x = new RegExp(5);",
            "expected `string`, found `number`",
        ),
        (
            "const s: string = \"a\"; const x = s.replaceAll(/a/, \"b\");",
            "`replaceAll` needs a regular expression with the `g` flag",
        ),
        (
            "const x: RegExp = \"a\";",
            "expected `RegExp`, found `string`",
        ),
    ] {
        expect_error(body, message);
    }
}

#[test]
fn regular_expressions_are_accepted() {
    expect_accepted(
        "class M { re: RegExp; constructor(p: string) { this.re = new RegExp(p, \"g\"); } } \
         function t(re: RegExp, s: string): boolean { return re.test(s); } \
         function f(s: string): number { \
           const a = s.replace(/a/g, \"b\"); const b = s.split(/,/); const c = s.match(/a/); \
           const d = s.search(/a/); const e = s.replaceAll(/a/g, \"c\"); const m = new M(\"x\"); \
           return a.length + b.length + d + e.length + (c === null ? 0 : 1); }",
    );
}
