//! Type errors in programs of more than one file.

use tsrs_checker::check;
use tsrs_frontend::{Found, parse_files};

/// The errors of a program whose first file is the one being built.
fn errors(files: &[(&str, &str)]) -> Vec<String> {
    let read = |path: &str| {
        let file = files.iter().find(|(name, _)| *name == path);
        let (_, text) = file.ok_or("no such file")?;
        Ok(Found {
            id: path.to_string(),
            text: text.to_string(),
        })
    };
    let parsed = parse_files(files[0].0, read).unwrap_or_else(|f| panic!("{}", f.render()));
    match check(&parsed.program) {
        Ok(_) => Vec::new(),
        Err(errors) => errors.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn each_error_names_its_file_and_line() {
    let main = "import { half } from \"./a\";\n\nexport function run(): string { return half(1); }";
    let a =
        "export function half(n: number): number {\n  const x: boolean = n;\n  return n / 2;\n}";
    assert_eq!(
        errors(&[("main.ts", main), ("a.ts", a)]),
        [
            "a.ts:2:22: error: expected `boolean`, found `number`",
            "main.ts:3:40: error: expected `string`, found `number`",
        ]
    );
}

#[test]
fn files_share_functions_that_javascript_cannot_call() {
    // Only the file being built is held to the rule about exports.
    let main =
        "import { sum } from \"./a\";\nexport function run(): number { return sum([1, 2]); }";
    let a = "export function sum(values: number[]): number { return values[0]; }";
    assert_eq!(
        errors(&[("main.ts", main), ("a.ts", a)]),
        Vec::<String>::new()
    );
}

#[test]
fn files_that_never_run_are_checked_too() {
    let main = "import type { P } from \"./a\";\nexport function run(): void {}";
    let a = "export interface P { x: number }\nconst x: number = true;";
    assert_eq!(
        errors(&[("main.ts", main), ("a.ts", a)]),
        ["a.ts:2:19: error: expected `number`, found `boolean`"]
    );
}

#[test]
fn errors_tell_apart_two_types_of_one_name() {
    let main = "import { make } from \"./a\";
interface Item { x: number }
export function run(): void { const item: Item = make(); }";
    let a = "export interface Item { y: number }
export function make(): Item { return { y: 1 }; }";
    // `a.ts` comes first, but the file being built keeps the plain name.
    assert_eq!(
        errors(&[("main.ts", main), ("a.ts", a)]),
        ["main.ts:3:50: error: expected `Item`, found `import(\"a.ts\").Item`"]
    );
}

#[test]
fn errors_use_the_name_written_when_it_means_one_thing() {
    let main =
        "import { a } from \"./a\";\nfunction helper(): void {}\nexport function run(): void {}";
    let a = "function helper(): number {}\nexport function a(): void {}";
    assert_eq!(
        errors(&[("main.ts", main), ("a.ts", a)]),
        ["a.ts:1:10: error: function `helper` does not return a value on every path"]
    );
}
