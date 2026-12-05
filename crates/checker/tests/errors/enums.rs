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
        (
            "const r: Record<Color, string> = { [Color.Red]: \"r\" };",
            "property `5` is missing, which `Record<Color, string>` requires",
        ),
        (
            "const r: Record<Color, string> = { [Color.Red]: \"a\", [Color.Green]: \"b\", [Color.Blue]: \"c\" }; r[d] = \"x\";",
            "expected `Color`, found `Dir`",
        ),
        (
            "const r: Record<Dir, number> = { [Dir.Up]: 1, [Dir.Down]: 2 }; delete r[Dir.Up];",
            "a key of `Record<Dir, number>` cannot be deleted: its keys are fixed",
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
fn enums_are_accepted() {
    expect_accepted(&source(
        "const a: Color = Color.Green; c = Color.Blue; const same: boolean = c === a && c !== Color.Red; \
         const less: boolean = c < Color.Blue; x = c + 1; n = c; x = Color.Red * 2; const flags: number = Color.Red | Color.Blue; \
         const name: string = Color[c]; const maybe: string | undefined = Color[n]; const other: string | undefined = Color[7]; const first: string = Color[0]; \
         const word: Dir = Dir.Down; d = Dir.Up; const text: string = d; t = d + \"!\"; t = `${c}${d}`; \
         const same2: boolean = d === Dir.Up; const items: Color[] = [Color.Red, c]; const m: Map<Color, Dir> = new Map(); m.set(c, d); \
         const q: Color | null = null; const w: Color | null = c; \
         const labels: Record<Color, string> = { [Color.Blue]: \"b\", [Color.Red]: \"r\", [Color.Green]: \"g\" }; \
         t = labels[c] + labels[Color.Red]; labels[c] = \"x\"; labels[Color.Green] += \"!\"; \
         const speeds: Record<Dir, number> = { [Dir.Up]: 1, [Dir.Down]: 2 }; x = speeds[d] + speeds[Dir.Up]; speeds[d] *= 2; \
         const keys: string[] = Object.keys(labels); const open: Record<string, number> = {}; open[c] = 1; open[Color.Blue] = 2; \
         switch (c) { case Color.Red: n = 1; break; case Color.Green: n = 2; break; default: n = 3; } \
         switch (d) { case Dir.Up: t = \"u\"; break; case Dir.Down: t = \"d\"; break; }",
    ));
}

#[test]
fn a_switch_naming_every_member_returns() {
    let function =
        |cases: &str| format!("{SETUP}\nfunction g(c: Color): i32 {{ switch (c) {{ {cases} }} }}");
    expect_accepted(&function(
        "case Color.Red: return 1; case Color.Green: case Color.Blue: return 2;",
    ));
    expect_accepted(&function("case Color.Red: return 1; default: return 2;"));
    // One member left out: some value falls through.
    let found: Vec<String> = errors(&function(
        "case Color.Red: return 1; case Color.Blue: return 2;",
    ))
    .into_iter()
    .map(|e| e.message)
    .collect();
    assert_eq!(
        found,
        ["function `g` does not return a value on every path"]
    );
}
