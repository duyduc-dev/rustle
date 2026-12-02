//! The page.

use super::expect_page_error;

#[test]
fn page_operations_check_their_values() {
    expect_page_error("e.textContent = 1;", "expected `string`, found `number`");
    expect_page_error("e.textContent = null;", "`string` cannot be `null`");
    expect_page_error(
        "e.textContent -= s;",
        "field `textContent` is a `string`, so it can only be assigned with `=` or `+=`",
    );
    expect_page_error(
        "e.appendChild(s);",
        "expected `HTMLElement`, found `string`",
    );
    expect_page_error(
        "e.appendChild(m);",
        "expected `HTMLElement`, found `HTMLElement | null`",
    );
    expect_page_error(
        "e.appendChild();",
        "`appendChild` expects 1 argument, found 0",
    );
    expect_page_error(
        "document.createElement(1);",
        "expected `string`, found `number`",
    );
    expect_page_error("m.textContent = s;", "`m` may be `null`");
    expect_page_error(
        "const found: HTMLElement = document.getElementById(s);",
        "expected `HTMLElement`, found `HTMLElement | null`",
    );
}

#[test]
fn only_part_of_an_element_is_supported() {
    expect_page_error(
        "e.click();",
        "method `click` is not supported on `HTMLElement`",
    );
    expect_page_error(
        "const x: string = e.title;",
        "property `title` is not supported on `HTMLElement`",
    );
    expect_page_error(
        "e.title = s;",
        "property `title` cannot be assigned on `HTMLElement`",
    );
    expect_page_error(
        "const t: string = `${e}`;",
        "cannot turn `HTMLElement` into text",
    );
    expect_page_error(
        "const b: boolean = e === s;",
        "cannot compare `HTMLElement` with `string`",
    );
}

#[test]
fn only_inputs_have_a_value() {
    expect_page_error(
        "const v: string = e.value;",
        "property `value` is not supported on `HTMLElement`",
    );
    expect_page_error(
        "e.checked = true;",
        "property `checked` cannot be assigned on `HTMLElement`",
    );
    // As in TS, only a tag written in place gives an input.
    expect_page_error(
        "const i: HTMLInputElement = document.createElement(s);",
        "expected `HTMLInputElement`, found `HTMLElement`",
    );
    expect_page_error(
        "const i: HTMLInputElement = e;",
        "expected `HTMLInputElement`, found `HTMLElement`",
    );
    // An input seen as an element has lost what only inputs have.
    expect_page_error(
        "const x: HTMLElement = document.createElement(\"input\"); x.value = s;",
        "property `value` cannot be assigned on `HTMLElement`",
    );
    // An array of inputs is not an array of elements: either could be added to.
    expect_page_error(
        "const a: HTMLInputElement[] = []; const b: HTMLElement[] = a;",
        "expected `HTMLElement[]`, found `HTMLInputElement[]`",
    );
}

#[test]
fn input_properties_have_types() {
    let input = "const i: HTMLInputElement = document.createElement(\"input\");";
    expect_page_error(
        &format!("{input} i.value = 1;"),
        "expected `string`, found `number`",
    );
    expect_page_error(
        &format!("{input} i.checked = s;"),
        "expected `boolean`, found `string`",
    );
    expect_page_error(
        &format!("{input} i.checked += true;"),
        "field `checked` is a `boolean`, so it can only be assigned with `=`",
    );
}

#[test]
fn attributes_may_be_missing() {
    expect_page_error(
        "const a: string = e.getAttribute(s);",
        "expected `string`, found `string | null`",
    );
    expect_page_error(
        "e.setAttribute(s);",
        "`setAttribute` expects 2 arguments, found 1",
    );
    expect_page_error("e.setAttribute(s, 1);", "expected `string`, found `number`");
    expect_page_error("e.remove(e);", "`remove` expects 0 arguments, found 1");
}

#[test]
fn listeners_are_arrows_for_known_events() {
    for body in [
        "e.addEventListener(\"scroll\", (): void => {});",
        "e.addEventListener(s, (): void => {});",
    ] {
        expect_page_error(body, "this event is not supported");
    }
    // JS would add a function only once, however often it is passed.
    expect_page_error(
        "e.addEventListener(\"click\", log);",
        "a listener must be an arrow function written here",
    );
    expect_page_error(
        "e.addEventListener(\"click\", (): i32 => { return 1; });",
        "expected `() => void`, found `() => i32`",
    );
    expect_page_error(
        "e.addEventListener(\"click\");",
        "`addEventListener` expects 2 arguments, found 1",
    );
    expect_page_error(
        "e.addEventListener(\"click\", (k: KeyboardEvent): void => {});",
        "only a `keydown`, `keyup` or `submit` listener can receive the event",
    );
    expect_page_error(
        "e.addEventListener(\"keydown\", (k: string): void => {});",
        "expected `(KeyboardEvent) => void`, found `(string) => void`",
    );
    expect_page_error(
        "e.addEventListener(\"keydown\", (k: KeyboardEvent): void => { const c: string = k.code; });",
        "property `code` is not supported on `KeyboardEvent`",
    );
}
