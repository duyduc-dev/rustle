//! The page.

use super::expect_body_error;
use super::expect_error;
use tsrs_frontend::parse;

#[test]
fn only_part_of_document_is_supported() {
    let help = "tsrs supports `document.getElementById(id)`, `document.createElement(tag)`, \
                `document.querySelector(selector)` and `querySelectorAll(selector)`";
    for (body, message) in [
        (
            "document.getElementsByTagName(\"p\");",
            "`document.getElementsByTagName` is not supported",
        ),
        (
            "let t: string = document.title;",
            "`document.title` is not supported",
        ),
        (
            "let d: number = document;",
            "`document` cannot be used as a value",
        ),
    ] {
        let source = format!("function f(): void {{\n{body}\n}}");
        let error = parse("t.ts", &source).unwrap_err();
        assert_eq!(error.message, message, "source:\n{source}");
        assert_eq!(error.help.as_deref(), Some(help), "source:\n{source}");
    }
    expect_body_error("window.alert(\"x\");", "`window.alert` is not supported");
}

#[test]
fn names_of_the_loader_cannot_be_exported() {
    for name in ["makeClosure", "wasm_bindgen_x"] {
        let source = format!("export function {name}(): void {{}}");
        assert!(parse("t.ts", &source).is_err(), "{name}");
    }
}

#[test]
fn element_type_names_are_taken() {
    expect_error(
        "interface HTMLElement { a: number; }",
        "t.ts:1:11: error: `HTMLElement` is a reserved type name",
    );
    expect_error(
        "type HTMLElement = number;",
        "t.ts:1:6: error: `HTMLElement` is a reserved type name",
    );
    for name in ["HTMLInputElement", "KeyboardEvent"] {
        expect_error(
            &format!("interface {name} {{ a: number; }}"),
            &format!("t.ts:1:11: error: `{name}` is a reserved type name"),
        );
    }
}

#[test]
fn only_programs_that_mention_the_page_need_one() {
    let uses_dom = |source: &str| parse("t.ts", source).unwrap().uses_dom;
    assert!(!uses_dom("function f(): void {}"));
    assert!(uses_dom("function f(e: HTMLElement): void {}"));
    assert!(uses_dom("function f(e: HTMLInputElement | null): void {}"));
    assert!(uses_dom("function f(e: KeyboardEvent): void {}"));
    assert!(uses_dom("function f(e: HTMLElement[] | null): void {}"));
    assert!(uses_dom(
        "function f(): void { document.createElement(\"p\"); }"
    ));
    // The file's own `document` is not the browser's.
    assert!(!uses_dom(
        "function f(document: number): number { return document; }"
    ));
}

#[test]
fn timers_may_be_called_on_window() {
    for source in [
        "function f(): void { const id: number = window.setTimeout((): void => {}, 5); window.clearTimeout(id); }",
        "function f(): void { globalThis.setInterval((): void => {}, 5); }",
    ] {
        if let Err(error) = parse("t.ts", source) {
            panic!("{source}: {}", error.message);
        }
    }
    // Only the timers, and only where `window` is the browser's.
    expect_body_error("window.alert(\"x\");", "`window.alert` is not supported");
}

#[test]
fn storage_has_four_methods() {
    expect_body_error(
        "localStorage.key(0);",
        "`localStorage.key` is not supported",
    );
}
