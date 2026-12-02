//! `Record<string, V>`, `Object.keys` and `Object.values`.

use super::errors;
use super::expect_accepted;

fn source(body: &str) -> String {
    format!(
        "class Holder {{ inner: Record<string, i32> = {{}}; }}\n\
         type Color = \"red\" | \"green\";\n\
         function f(fx: Record<Color, i32>, c: Color, r: Record<string, i32>, rn: Record<number, string>, m: Map<string, i32>, i: i32, t: string): void {{ {body} }}"
    )
}

#[test]
fn records_are_checked() {
    for (body, message) in [
        ("i = r[t];", "expected `i32`, found `i32 | undefined`"),
        ("r[t] = t;", "expected `i32`, found `string`"),
        (
            "r.get(t);",
            "method `get` is not supported on `Record<string, i32>`",
        ),
        (
            "const x: Record<string, i32> = { a: t };",
            "expected `i32`, found `string`",
        ),
        (
            "const x: Record<string, i32> = m;",
            "expected `Record<string, i32>`, found `Map<string, i32>`",
        ),
        (
            "const k = Object.keys(m);",
            "`Object.keys` takes a `Record`, found `Map<string, i32>`",
        ),
        (
            "for (const k in m) {}",
            "`for ... in` takes a `Record`, found `Map<string, i32>`",
        ),
        (
            "for (const k in i) {}",
            "`for ... in` takes a `Record`, found `i32`",
        ),
        (
            "for (const k in r) { i = k; }",
            "expected `i32`, found `string`",
        ),
        (
            "const k: i32[] = Object.keys(r);",
            "expected `i32[]`, found `string[]`",
        ),
        (
            "delete m[t];",
            "`delete` takes a key of a `Record`, found `Map<string, i32>`",
        ),
        (
            "const b: boolean = t in m;",
            "the `in` operator takes a `Record`, found `Map<string, i32>`",
        ),
        ("const b: i32 = t in r;", "expected `i32`, found `boolean`"),
        ("rn[t] = \"x\";", "expected `number`, found `string`"),
        (
            "const x: string = rn[i];",
            "expected `string`, found `string | undefined`",
        ),
        (
            "const x: Record<string, string> = rn;",
            "expected `Record<string, string>`, found `Record<number, string>`",
        ),
        (
            "const x: Record<Color, i32> = { red: 1 };",
            "property `green` is missing, which `Record<\"green\" | \"red\", i32>` requires",
        ),
        (
            "const x: Record<Color, i32> = { red: 1, green: 2, blue: 3 };",
            "`blue` is not a key of `Record<\"green\" | \"red\", i32>`",
        ),
        (
            "i = fx.blue;",
            "`blue` is not a key of `Record<\"green\" | \"red\", i32>`",
        ),
        (
            "fx.blue = 1;",
            "`blue` is not a key of `Record<\"green\" | \"red\", i32>`",
        ),
        (
            "i = fx[t];",
            "expected `\"green\" | \"red\"`, found `string`",
        ),
        (
            "delete fx.red;",
            "a key of `Record<\"green\" | \"red\", i32>` cannot be deleted: its keys are fixed",
        ),
        (
            "delete fx[c];",
            "a key of `Record<\"green\" | \"red\", i32>` cannot be deleted: its keys are fixed",
        ),
        (
            "const x: Record<Color, i32> = r;",
            "expected `Record<\"green\" | \"red\", i32>`, found `Record<string, i32>`",
        ),
        (
            "const e = Object.entries(r);",
            "`Object.entries` can only be looped over, as in `for (const [key, value] of Object.entries(r))`",
        ),
        (
            "for (const [k, v] of Object.entries(m)) {}",
            "`Object.entries` takes a `Record`, found `Map<string, i32>`",
        ),
        (
            "for (const [k, v] of Object.entries(r)) { i = k; }",
            "expected `i32`, found `string`",
        ),
        (
            "const x = rn.foo;",
            "`Record<number, string>` has no property `foo`",
        ),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
}

#[test]
fn records_are_accepted() {
    expect_accepted(&source(
        "r[t] = (r[t] ?? 0) + 1; const x: Record<string, string> = { a: t, \"b-c\": t }; \
         const k: string[] = Object.keys(r); const v: i32[] = Object.values(r); \
         for (const key of Object.keys(r)) { i = r[key] ?? 0; } for (const key in r) { i += r[key] ?? 0; } \
         for (let key in fx) { t = key; } const e: Record<string, i32[]> = {}; \
         rn[1] = \"a\"; rn[i] = \"b\"; rn[2.5] = \"c\"; const s: string | undefined = rn[i]; \
         r[i] = 1; r[0.5] = 2; delete r[i]; const numbered: boolean = i in r; const back: i32 | undefined = r[i]; \
         const known: boolean = i in rn; delete rn[i]; const ks: string[] = Object.keys(rn); \
         const lit: Record<number, string> = { 1: \"x\", 2: \"y\" }; const vs: string[] = Object.values(rn); \
         for (const [k, v] of Object.entries(r)) { t = k; i = v; } \
         for (const [k, v] of Object.entries(rn)) { t = k + v; } \
         for (const [k, v] of Object.entries(fx)) { t = k; i = v + 1; } \
         console.log(r); console.log([r, r]); console.log(new Holder()); console.log(fx); \
         const mixed: Record<string | number, i32> = {}; mixed[i] = 1; mixed[t] = 2; \
         fx.red = 1; fx[\"green\"] = 2; fx[c] = 3; i = fx.red + fx[c] + fx[\"green\"]; fx[c] += 1; fx.green *= 2; \
         const lit2: Record<Color, string> = { green: \"g\", red: \"r\" }; const none: boolean = \"blue\" in fx || t in rn || i in fx; \
         const fk: string[] = Object.keys(fx); const fv: i32[] = Object.values(fx); \
         const dotted: i32 | undefined = r.apple; r.pear = 3; delete r.apple; i = r.apple ?? 0; \
         const ints: Record<i32, boolean> = {}; ints[i] = true; \
         if (t in r) { delete r[t]; } const has: boolean = \"a\" in r && !(t in r); delete r[\"b\"];",
    ));
}

#[test]
fn a_record_can_be_changed_in_place() {
    // A missing key stops the program, where JS gives `NaN` or `"undefined..."`.
    for body in [
        "r[t] += 1;",
        "r.apple += 1;",
        "r[t] -= i; r[t] *= 2;",
        "rs[t] += \"x\";",
    ] {
        let source = source(body).replace("m: Map", "rs: Record<string, string>, m: Map");
        assert_eq!(errors(&source), [], "{body}");
    }
}
