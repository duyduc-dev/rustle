//! `export const name = (...): T => ...`.

use tsrs_frontend::parse;

#[test]
fn a_const_given_an_arrow_function_is_exported() {
    let source = "export const a = (n: number): number => b(n), b = (n: number): number => n;
function c(): number { return a(1); }
const d: number = b(2);";
    let program = parse("t.ts", source).unwrap();
    let found: Vec<(&str, bool)> = program
        .functions
        .iter()
        .map(|function| (function.name.as_str(), function.exported))
        .collect();
    assert_eq!(found, [("a", true), ("b", true), ("c", false)]);
}

#[test]
fn exported_const_functions_have_rules() {
    let own = "an exported function needs an `export const` of its own";
    for (source, message) in [
        (
            "export let a = (): void => {};",
            "only `const` values can be exported to JavaScript for now",
        ),
        ("export const a: () => void = (): void => {};", own),
        ("export const a = (): void => {}, b = 1;", own),
        (
            "export const a = (n: number) => n;",
            "this arrow function needs a return type annotation",
        ),
        (
            "export const a = async (): void => {};",
            "async functions are not supported yet",
        ),
        (
            "export const a = (n): void => {};",
            "parameter `n` needs a type annotation",
        ),
        (
            "export const a = (): void => { this.x(); };",
            "`this` can only be used in a method or constructor",
        ),
        (
            "export const a = (): void => {}; function a(): void {}",
            "function `a` is declared twice",
        ),
        (
            "export const a = (): void => {}; const a: number = 1;",
            "`a` is declared twice",
        ),
        (
            "export const then = (): void => {};",
            "`then` is a reserved name and cannot be exported",
        ),
        // As in TS, it does not exist before its line.
        (
            "const x: number = a(); export const a = (): number => 1;",
            "`a` is used before its declaration",
        ),
        (
            "const x: () => number = a; export const a = (): number => 1;",
            "`a` is used before its declaration",
        ),
        ("export const a = (): number => 1, b: number = 2;", own),
    ] {
        match parse("t.ts", source) {
            Ok(_) => panic!("expected an error for: {source}"),
            Err(error) => assert_eq!(error.message, message, "{source}"),
        }
    }
}

/// The names of the variables added so that a function can tell whether it has
/// been declared.
fn guarded(source: &str) -> Vec<String> {
    let program = parse("t.ts", source).unwrap();
    program
        .globals
        .iter()
        .filter_map(|global| global.name.strip_prefix("__declared_"))
        .map(str::to_string)
        .collect()
}

#[test]
fn only_what_could_be_reached_early_checks_its_declaration() {
    let early = "function early(): number { return late(1); }
const x: number = early();
export const late = (n: number): number => n;
export const alone = (n: number): number => n > 0 ? alone(n - 1) : 0;";
    assert_eq!(guarded(early), ["late"]);
    // Nothing is called before it is declared.
    let after = "const x: number = 1;
export const a = (): number => 1;
const y: number = a();
function f(): number { return a(); }";
    assert!(guarded(after).is_empty());
}
