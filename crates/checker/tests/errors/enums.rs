//! `enum`: numbers or texts that have names.

use super::errors;
use super::expect_accepted;

const SETUP: &str = "
enum Color { Red, Green = 5, Blue }
enum Dir { Up = \"UP\", Down = \"DOWN\" }
enum Shape { Circle, Square }
";

fn source(body: &str) -> String {
    format!(
        "{SETUP}\nfunction f(c: Color, d: Dir, n: i32, x: number, t: string): void {{ {body} }}"
    )
}

#[test]
fn enums_are_checked() {
    for (body, message) in [
        ("const v: Color = 1;", "expected `Color`, found `number`"),
        ("const v: Color = n;", "expected `Color`, found `i32`"),
        ("const v: Dir = \"UP\";", "expected `Dir`, found `string`"),
        ("const v: Dir = Color.Red;", "expected `Dir`, found `Color`"),
        (
            "const b = c === Shape.Circle;",
            "cannot compare `Color` with `Shape`",
        ),
        (
            "const b = d === \"UP\";",
            "cannot compare `Dir` with `string`",
        ),
        (
            "const k: string = Color[n];",
            "expected `string`, found `string | undefined`",
        ),
        ("t = c;", "expected `string`, found `Color`"),
        ("const v: Dir = c;", "expected `Dir`, found `Color`"),
    ] {
        let found: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
}

#[test]
fn enums_are_accepted() {
    expect_accepted(&source(
        "const a: Color = Color.Green; c = Color.Blue; const same: boolean = c === a && c !== Color.Red; \
         const less: boolean = c < Color.Blue; x = c + 1; n = c; x = Color.Red * 2; const flags: number = Color.Red | Color.Blue; \
         const name: string = Color[c]; const maybe: string | undefined = Color[n]; const other: string | undefined = Color[7]; \
         const word: Dir = Dir.Down; d = Dir.Up; const text: string = d; t = d + \"!\"; t = `${c}${d}`; \
         const same2: boolean = d === Dir.Up; const items: Color[] = [Color.Red, c]; const m: Map<Color, Dir> = new Map(); m.set(c, d); \
         const q: Color | null = null; const w: Color | null = c; \
         switch (c) { case Color.Red: n = 1; break; case Color.Green: n = 2; break; default: n = 3; } \
         switch (d) { case Dir.Up: t = \"u\"; break; case Dir.Down: t = \"d\"; break; }",
    ));
}
