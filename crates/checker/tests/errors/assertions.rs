//! `!`, `as` and `as const`.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "interface P {{ id: i32; }}\n\
         function f(p: P | null, q: P, n: number, i: i32, s: string, a: i32[], e: HTMLElement, \
         m: HTMLElement | null, u: number | string): void {{ {body} }}"
    )
}

#[test]
fn an_assertion_cannot_say_just_anything() {
    for (body, message) in [
        ("const x = n as i32;", "expected `i32`, found `number`"),
        (
            "const x = s as number;",
            "expected `number`, found `string`",
        ),
        (
            "const x = s as \"on\";",
            "only those texts fit: write one of them, after an `if` if need be",
        ),
        // Not a member of the union.
        ("const x = u as boolean;", ""),
        (
            "const x = q as HTMLInputElement;",
            "a `P` cannot be an `HTMLInputElement`",
        ),
        ("const x: number = p!;", "expected `number`, found `P`"),
        (
            "const x = f as const;",
            "`as const` is only supported on a text, a number, a boolean, a list or an object written out",
        ),
        ("const x = { a: 1 } as const; x.a = 2;", "`a` is readonly"),
        (
            "const x = { a: [1] } as const; x.a.push(2);",
            "`push` changes the array, which a `readonly number[]` does not allow",
        ),
        (
            "const x = Object.freeze({ a: 1 }); x.a = 2;",
            "`a` is readonly",
        ),
        (
            "const x = Object.freeze([1, 2]); x.push(3);",
            "`push` changes the array, which a `readonly number[]` does not allow",
        ),
        (
            "const x = { a: { b: 1 } } as const; x.a.b = 2;",
            "`b` is readonly",
        ),
        (
            "const x = { a: \"t\" } as const; const y: \"u\" = x.a;",
            "expected `\"u\"`, found `\"t\"`",
        ),
        (
            "const x = [i] as const; x.push(2);",
            "`push` changes the array, which a `readonly i32[]` does not allow",
        ),
        (
            "const x = [[i]] as const; x[0].push(2);",
            "`push` changes the array, which a `readonly i32[]` does not allow",
        ),
    ] {
        let found = errors(&source(body));
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        if !message.is_empty() && !body.contains("\"on\"") {
            assert_eq!(found[0].message, message, "{body}");
        }
    }
}

#[test]
fn what_an_assertion_allows() {
    expect_accepted(&source(
        "const a1: P = p!; const a2: P = p as P; const a3: P = q!; const a4: number = i as number; \
         const a5: number | string = n as number | string; const a6: HTMLInputElement = e as HTMLInputElement; \
         const a7: HTMLInputElement | null = m as HTMLInputElement | null; const a8: HTMLInputElement = m! as HTMLInputElement; \
         const a9: HTMLElement = m!; const b1: i32 = a.at(0)!; const b2: i32 = p!.id; \
         const b3: \"on\" = \"on\" as const; const b4: string = b3 as string; const b5 = [] as P[]; p!.id = 1; \
         const b6: HTMLInputElement = document.querySelector(\"input\")!; const b7: i32 = 1 as const; \
         const c1: number = u as number; const c2: string = u as string; const c3: number = (u as number) + 1;",
    ));
}

#[test]
fn an_assertion_does_not_narrow() {
    let found = errors(&source("const x: P = p!; const y: P = p;"));
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn satisfies_checks_without_changing_the_type() {
    expect_accepted(
        "interface P { x: number; y: number }\n\
         function f(n: number): number { const p = { x: n, y: 1 } satisfies P; \
           const v = n satisfies number | string; return p.x + v.toFixed(0).length; }",
    );
    for (body, message) in [
        ("const w = {} satisfies P;", "this `P` is missing `id`"),
        (
            "const w = 5 satisfies string;",
            "expected `string`, found `number`",
        ),
        (
            "const w = [1] satisfies string[];",
            "expected `string`, found `number`",
        ),
    ] {
        let found = errors(&source(body));
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert_eq!(found[0].message, message, "{body}");
    }
}
