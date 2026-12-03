//! Programs of more than one file: `import` and `export`.

use tsrs_frontend::{Found, Parsed, parse_files};

/// Reads a program whose first file is the one being built.
fn read(files: &[(&str, &str)]) -> Result<Parsed, String> {
    let found = |path: &str| {
        let file = files.iter().find(|(name, _)| *name == path);
        let (_, text) = file.ok_or("no such file")?;
        Ok(Found {
            id: path.to_string(),
            text: text.to_string(),
        })
    };
    parse_files(files[0].0, found).map_err(|failure| failure.error.to_string())
}

/// A library that the cases below import.
const LIB: &str = "export interface P { x: number }
export class C {}
export type Id = number;
export function f(): void {}
export const limit: number = 1;
export let count: number = 0;
function hidden(): void {}";

/// The error for a file that imports `LIB` as `./lib`.
fn error_with_lib(main: &str) -> String {
    match read(&[("main.ts", main), ("lib.ts", LIB)]) {
        Ok(_) => panic!("expected an error for:\n{main}"),
        Err(error) => error,
    }
}

#[test]
fn takes_what_another_file_exports() {
    let main = "import { f as g, C, limit, count } from \"./lib.ts\";
import type { P, Id, C as Kind } from \"./lib\";
export function run(p: P, c: Kind): Id { g(); const made: C = new C(); return limit + count; }";
    let parsed = read(&[("main.ts", main), ("lib.ts", LIB)]).unwrap();
    assert_eq!(parsed.sources.len(), 2);
}

#[test]
fn only_the_file_being_built_exports_to_javascript() {
    let main = "import { a } from \"./lib\";\nexport function b(): void { a(); }";
    let lib = "export function a(): void {}\nexport function then(): void {}";
    let parsed = read(&[("main.ts", main), ("lib.ts", lib)]).unwrap();
    let exported: Vec<&str> = parsed
        .program
        .functions
        .iter()
        .filter(|function| function.exported)
        .map(|function| function.name.as_str())
        .collect();
    assert_eq!(exported, ["b"]);
}

#[test]
fn imports_have_rules() {
    for (main, message) in [
        (
            "import { g } from \"./lib\";",
            "main.ts:1:10: error: \"./lib\" declares no `g`",
        ),
        (
            "import { hidden } from \"./lib\";",
            "main.ts:1:10: error: `hidden` is not exported by \"./lib\"",
        ),
        (
            "import { P } from \"./lib\";",
            "main.ts:1:10: error: `P` is a type: import it with `import type`",
        ),
        (
            "import { Id } from \"./lib\";",
            "main.ts:1:10: error: `Id` is a type: import it with `import type`",
        ),
        (
            "import type { f } from \"./lib\";",
            "main.ts:1:15: error: `f` is not a type",
        ),
        (
            "import { type limit } from \"./lib\";",
            "main.ts:1:15: error: `limit` is not a type",
        ),
        (
            "import { f, f } from \"./lib\";",
            "main.ts:1:13: error: `f` is declared twice",
        ),
        (
            "import { f as g } from \"./lib\";\nfunction g(): void {}",
            "main.ts:1:15: error: `g` is declared twice",
        ),
        (
            "import { f as __x } from \"./lib\";",
            "main.ts:1:15: error: `__x` is a reserved name",
        ),
        (
            "import type { P as Array } from \"./lib\";",
            "main.ts:1:20: error: `Array` is a reserved type name",
        ),
        (
            "import f from \"./lib\";",
            "main.ts:1:8: error: default imports are not supported",
        ),
        (
            "import * as lib from \"./lib\";",
            "main.ts:1:8: error: `import * as` is not supported",
        ),
        (
            "import \"./lib\";",
            "main.ts:1:1: error: an import must say what it takes",
        ),
        (
            "import { f } from \"lib\";",
            "main.ts:1:19: error: cannot import \"lib\": only files of your own project can be imported",
        ),
        (
            "import { f } from \"./other\";",
            "main.ts:1:19: error: cannot read `other.ts`: no such file",
        ),
        (
            "import type { C } from \"./lib\";\nfunction g(): void { const c: C = new C(); }",
            "main.ts:2:39: error: `C` was imported with `import type`, so it can only be used as a type",
        ),
        (
            "import { count } from \"./lib\";\nfunction g(): void { count = 1; }",
            "main.ts:2:22: error: cannot assign to `count` because it is imported",
        ),
        // A name the file did not import means nothing in it.
        (
            "import { f } from \"./lib\";\nfunction g(): void { hidden(); }",
            "main.ts:2:22: error: cannot find function `hidden`",
        ),
        (
            "import { f as h } from \"./lib\";\nfunction g(): void { f(); }",
            "main.ts:2:22: error: cannot find function `f`",
        ),
        (
            "import { f } from \"./lib\";\nfunction g(p: P): void {}",
            "main.ts:2:15: error: cannot find type `P`",
        ),
        // A name cannot be both imported and declared.
        (
            "import { f } from \"./lib\";\nfunction f(): void {}",
            "main.ts:1:10: error: `f` is declared twice",
        ),
    ] {
        assert_eq!(error_with_lib(main), message, "source:\n{main}");
    }
}

#[test]
fn files_may_declare_the_same_names() {
    let main = "import { a } from \"./a\";
interface Item { x: number }
function helper(item: Item): number { return item.x; }
export function run(): number { return helper({ x: a() }); }";
    let a = "interface Item { y: number }
const helper: number = 1;
export function a(): number { const item: Item = { y: helper }; return item.y; }
export function run(): number { return 0; }";
    let program = read(&[("main.ts", main), ("a.ts", a)]).unwrap().program;
    let names: Vec<&str> = program
        .functions
        .iter()
        .map(|function| function.name.as_str())
        .collect();
    // The file being built keeps its names: JavaScript calls its exports.
    assert_eq!(names, ["a", "__m1_run", "helper", "run"]);
    let types: Vec<&str> = program.types.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(types, ["__m1_Item", "Item"]);
    assert_eq!(program.globals[0].name, "__m1_helper");
    assert_eq!(program.renamed.written("__m1_helper"), "helper");
}

#[test]
fn two_imports_of_one_name_need_another_for_one() {
    let a = "export function f(): void {}";
    let b = "export function f(): void {}";
    let main = "import { f } from \"./a\";\nimport { f } from \"./b\";";
    let error = read(&[("main.ts", main), ("a.ts", a), ("b.ts", b)]).unwrap_err();
    assert_eq!(error, "main.ts:2:10: error: `f` is declared twice");
    let main = "import { f } from \"./a\";\nimport { f as g } from \"./b\";";
    read(&[("main.ts", main), ("a.ts", a), ("b.ts", b)]).unwrap();
}

#[test]
fn errors_keep_the_names_as_written() {
    let a = "export interface Shape { kind: \"s\" }";
    // A mistake in `b.ts`, about its own `Shape`, which has another name inside.
    let b = "interface Shape { x: number }\ninterface Other { kind: \"o\" }
export type U = Shape | Other;";
    let main = "import type { Shape } from \"./a\";\nimport type { U } from \"./b\";";
    let error = read(&[("main.ts", main), ("a.ts", a), ("b.ts", b)]).unwrap_err();
    assert_eq!(
        error,
        "b.ts:3:17: error: `Shape` cannot be in a union without a `kind`"
    );
}

#[test]
fn what_cannot_be_exported_yet() {
    for (source, message) in [
        (
            "export default function f(): void {}",
            "default exports are not supported",
        ),
        (
            "function f(): void {}\nexport { f };",
            "export lists and re-exports are not supported",
        ),
        (
            "export * from \"./lib\";",
            "export lists and re-exports are not supported",
        ),
    ] {
        assert_eq!(super::message(source), message, "source:\n{source}");
    }
}

#[test]
fn errors_name_the_file_they_are_in() {
    let main = "import { f } from \"./sub/a\";";
    let a = "\n\nexport function f(): void { missing(); }";
    let error = read(&[("main.ts", main), ("sub/a.ts", a)]).unwrap_err();
    assert_eq!(
        error,
        "sub/a.ts:3:29: error: cannot find function `missing`"
    );
    let broken = "export function f(: void {}";
    let error = read(&[("main.ts", main), ("sub/a.ts", broken)]).unwrap_err();
    assert!(error.starts_with("sub/a.ts:1:"), "{error}");
}

#[test]
fn files_cannot_import_each_other() {
    let main = "import { a } from \"./a\";\nexport function m(): void {}";
    let a = "import { b } from \"./b\";\nexport function a(): void {}";
    let b = "import { a } from \"./a\";\nexport function b(): void {}";
    let error = read(&[("main.ts", main), ("a.ts", a), ("b.ts", b)]).unwrap_err();
    assert_eq!(
        error,
        "b.ts:1:19: error: circular import: a.ts -> b.ts -> a.ts"
    );
    let own = "import { m } from \"./main\";\nexport function m(): void {}";
    let error = read(&[("main.ts", own)]).unwrap_err();
    assert!(error.contains("circular import: main.ts -> main.ts"));
}

#[test]
fn files_may_import_each_others_types() {
    let main = "import { A } from \"./a\";\nexport interface M { a: A | null }\nexport function m(): void {}";
    let a = "import type { M } from \"./main\";\nexport class A { owner: M | null = null; }";
    read(&[("main.ts", main), ("a.ts", a)]).unwrap();
}

#[test]
fn files_run_after_what_they_import() {
    let main = "import { b } from \"./b\";\nimport { c } from \"./c\";\nimport type { D } from \"./d\";\nconst m: number = b + c;";
    let b = "import { c } from \"./c\";\nexport const b: number = c;";
    let c = "export const c: number = 1;";
    let d = "export interface D { x: number }\nconst d: number = 1;";
    let files = [("main.ts", main), ("b.ts", b), ("c.ts", c), ("d.ts", d)];
    let parsed = read(&files).unwrap();
    let order: Vec<&str> = parsed.sources.iter().map(|s| s.path.as_str()).collect();
    // `d.ts` is imported only for a type, so it never runs.
    assert_eq!(order, ["c.ts", "b.ts", "main.ts", "d.ts"]);
    let program = parsed.program;
    assert_eq!(program.initializer.unwrap().body.len(), 3);
    assert_eq!(program.unrun.unwrap().body.len(), 1);
    assert_eq!(program.files.entry().name, "main.ts");
}

#[test]
fn braces_around_a_type_still_run_the_file() {
    let main = "import { type D } from \"./d\";\nexport function m(): void {}";
    let d = "export interface D { x: number }\nconst d: number = 1;";
    let parsed = read(&[("main.ts", main), ("d.ts", d)]).unwrap();
    assert_eq!(parsed.program.initializer.unwrap().body.len(), 1);
    assert!(parsed.program.unrun.is_none());
}

/// A library with enums, for the cases below.
const ENUMS: &str = "export enum Color { Red, Green = 5 }
export enum Dir { Up = \"UP\", Down = \"DOWN\" }
enum Hidden { A }";

fn read_enums(main: &str) -> Result<Parsed, String> {
    read(&[("main.ts", main), ("enums.ts", ENUMS)])
}

#[test]
fn takes_an_enum_another_file_exports() {
    let main = "import { Color, Dir as Way } from \"./enums.ts\";
import type { Color as Hue } from \"./enums.ts\";
export function run(c: Color, h: Hue): number {
  const w: Way = Way.Up;
  const r: Record<Color, string> = { [Color.Red]: \"r\", [Color.Green]: \"g\" };
  switch (c) { case Color.Red: return 1; default: return h === Color.Green ? 2 : 3; }
}";
    read_enums(main).unwrap();
}

#[test]
fn an_enum_import_has_rules() {
    for (main, message) in [
        (
            "import { Hidden } from \"./enums.ts\";",
            "main.ts:1:10: error: `Hidden` is not exported by \"./enums.ts\"",
        ),
        (
            "import type { Color } from \"./enums.ts\";\nfunction g(): void { const c = Color.Red; }",
            "main.ts:2:32: error: `Color` was imported with `import type`, so it can only be used as a type",
        ),
        (
            "import { Color } from \"./enums.ts\";\nfunction Color(): void {}",
            "main.ts:1:10: error: `Color` is declared twice",
        ),
    ] {
        let error = read_enums(main)
            .err()
            .unwrap_or_else(|| panic!("no error for {main}"));
        assert_eq!(error, message, "{main}");
    }
}
