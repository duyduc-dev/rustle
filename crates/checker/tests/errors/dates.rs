//! `Date`.

use super::{expect_accepted, expect_error};

#[test]
fn what_dates_cannot_do_yet() {
    for (body, message) in [
        (
            "const d = new Date(); d.setFullYear(2000);",
            "method `setFullYear` is not supported on `Date`",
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
            "const d = new Date(); const e = new Date(); const x = d === e;",
            "cannot compare `Date` with `Date`",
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
           const a = new Date(); const b = new Date(s); const c = new Date(i); \
           return Date.now() + d.getTime() + a.getFullYear() + b.getUTCDay() + c.getMonth() \
             + d.toISOString().length; }",
    );
}
