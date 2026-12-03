//! `Date`.

use super::{expect_accepted, expect_error};

#[test]
fn what_dates_cannot_do_yet() {
    for (body, message) in [
        (
            "const d = new Date(); const t = d.toString(1);",
            "`toString` expects 0 arguments, found 1",
        ),
        (
            "const d = new Date(); const t = d.toLocaleDateString(5);",
            "expected `string`, found `number`",
        ),
        (
            "const d = new Date(); const t = d.toLocaleDateString(\"a\", \"b\");",
            "`toLocaleDateString` expects 0 to 1 arguments, found 2",
        ),
        (
            "const d = new Date(); const t = d.toDateString() + 1; const k: number = d.toDateString();",
            "expected `number`, found `string`",
        ),
        (
            "const d = new Date(); const x = d < 5;",
            "operator `<` needs numbers, found `Date` and `number`",
        ),
        (
            "const d = new Date(); const x = d - d;",
            "operator `-` needs numbers, found `Date` and `Date`",
        ),
        (
            "const d = new Date(); d.setUTCDate();",
            "`setUTCDate` expects 1 argument, found 0",
        ),
        (
            "const d = new Date(); d.setHours(1, 2, 3, 4, 5);",
            "`setHours` expects 1 to 4 arguments, found 5",
        ),
        (
            "const d = new Date(); d.setMonth(\"1\");",
            "expected `number`, found `string`",
        ),
        (
            "const d = new Date(); d.setTime(new Date());",
            "expected `number`, found `Date`",
        ),
        (
            "const d = new Date(); const s: string = d.setDate(1);",
            "expected `string`, found `number`",
        ),
        (
            "const d = new Date(); const x = d.year;",
            "property `year` does not exist on `Date`",
        ),
        (
            "const d = new Date(true);",
            "expected `number` or `string`, found `boolean`",
        ),
        (
            "const d = new Date(); const x: string = d.getTime();",
            "expected `string`, found `number`",
        ),
        (
            "const d = new Date(); const x = d === 5;",
            "cannot compare `Date` with `number`",
        ),
        (
            "const d = new Date(2020, \"1\");",
            "expected `number`, found `string`",
        ),
        (
            "const t = Date.UTC();",
            "`Date.UTC` expects 1 to 7 arguments, found 0",
        ),
        (
            "const t = Date.UTC(1, 2, 3, 4, 5, 6, 7, 8);",
            "`Date.UTC` expects 1 to 7 arguments, found 8",
        ),
        (
            "const t = Date.UTC(\"2020\");",
            "expected `number`, found `string`",
        ),
        (
            "const t = Date.parse(5);",
            "expected `string`, found `number`",
        ),
        (
            "const t = Date.parse();",
            "`Date.parse` expects 1 argument, found 0",
        ),
        (
            "const t: string = Date.parse(\"x\");",
            "expected `string`, found `number`",
        ),
        ("const x: Date = 5;", "expected `Date`, found `number`"),
    ] {
        expect_error(body, message);
    }
}

#[test]
fn dates_are_accepted() {
    expect_accepted(
        "class E { at: Date; constructor(ms: number) { this.at = new Date(ms); } } \
         function f(d: Date, s: string, i: i32): number { \
           const u = Date.UTC(2020, i) + Date.UTC(i) + Date.parse(s); const a = new Date(); const b = new Date(s); const p = new Date(2020, i, 3, 4); const q = new Date(i, 1, 1, 1, 1, 1, 1); const c = new Date(i); \
           d.setFullYear(2000); d.setUTCMonth(i, 1); d.setHours(1, 2, 3, 4); a.setTime(d.setSeconds(5));
           return Date.now() + d.getTime() + a.getFullYear() + b.getUTCDay() + c.getMonth() \
             + d.toISOString().length; }",
    );
    expect_accepted(
        "interface Ev { name: string; at: Date; } \
         function g(a: Date, e: Ev, m: Map<string, Date>): string { \
           console.log(a); console.log(\"at\", a, [a], e, m); \
           return JSON.stringify(a) + JSON.stringify(e); }",
    );
    expect_accepted(
        "function f(a: Date, b: Date, list: Date[]): boolean { \
           return a === b || a !== b || list[0] === a || (a === b) === (b !== a); }",
    );
    expect_accepted(
        "function f(a: Date, b: Date): string { \
           const lt = a < b || a <= b || a > b || a >= b; \
           return a.toString() + b.toDateString() + a.toTimeString() + b.toUTCString() \
             + a.toLocaleString() + a.toLocaleDateString(\"en-US\") + b.toLocaleTimeString(\"de-DE\") \
             + `${a}` + \"at \" + b + lt; }",
    );
}
