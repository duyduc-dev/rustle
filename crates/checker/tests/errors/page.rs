//! The page.

use super::errors;
use super::expect_accepted;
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
        "if (e) {}",
        "a condition must be a `boolean`, found `HTMLElement`",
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

#[test]
fn exports_cannot_pass_elements() {
    let messages: Vec<String> = errors("export function f(e: HTMLElement): void {}")
        .into_iter()
        .map(|e| e.message)
        .collect();
    assert_eq!(
        messages,
        [
            "exported function `f` cannot take or return an object, a function, a union, or an array of anything but numbers, booleans and strings"
        ]
    );
}

#[test]
fn elements_are_ordinary_values() {
    expect_accepted(
        "interface Row { label: HTMLElement; extra: HTMLElement | null; }\n\
         function pick(a: HTMLElement, b: HTMLElement | null): HTMLElement { return b ?? a; }\n\
         function same(a: HTMLElement, b: HTMLElement | null): boolean { return a === b; }\n\
         function f(): void {\n\
           const e: HTMLElement = document.createElement(\"p\");\n\
           const rows: Row[] = [{ label: e, extra: null }];\n\
           const found: HTMLElement | null = document.getElementById(\"a\");\n\
           if (found !== null) { found.appendChild(pick(rows[0].label, found)); }\n\
           for (const row of rows) { row.label.textContent += 1; }\n\
           e.addEventListener(\"click\", (): void => { e.textContent = \"x\"; });\n\
           return document.createElement(\"i\").appendChild(e);\n\
         }",
    );
}

#[test]
fn inputs_are_elements_too() {
    expect_accepted(
        "interface Entry { box: HTMLInputElement; any: HTMLElement | null; }\n\
         function show(e: HTMLElement): void { e.remove(); }\n\
         function pick(i: HTMLInputElement | null): HTMLElement | null { return i; }\n\
         function f(): void {\n\
           const i: HTMLInputElement = document.createElement(\"input\");\n\
           let e: HTMLElement = i;\n\
           let m: HTMLElement | null = i;\n\
           m = pick(i);\n\
           show(i);\n\
           e.appendChild(i);\n\
           const all: HTMLElement[] = [i, e];\n\
           const fields: Entry[] = [{ box: i, any: i }];\n\
           const same: boolean = i === e && e === i && m === i && i !== m;\n\
           const found: HTMLElement = m ?? i;\n\
           const spare: HTMLInputElement | null = i;\n\
           const mixed: HTMLElement = spare ?? e;\n\
           const maybe: HTMLElement | null = spare ?? m;\n\
           const other: HTMLElement | null = m ?? spare;\n\
           i.value += 1;\n\
           i.checked = !i.checked;\n\
           i.className += \" on\";\n\
           const type: string = i.getAttribute(\"type\") ?? \"text\";\n\
           i.addEventListener(\"keydown\", (event: KeyboardEvent): void => {\n\
             if (event.key === \"Enter\") { show(i); }\n\
           });\n\
           i.addEventListener(\"change\", (): void => {});\n\
         }",
    );
}

#[test]
fn queries_classes_and_styles_are_checked() {
    let source =
        |body: &str| format!("function f(e: HTMLElement, s: string, n: number): void {{ {body} }}");
    for (body, message) in [
        (
            "e.classList.item(0);",
            "method `item` is not supported on `classList`",
        ),
        (
            "e.style.item(0);",
            "method `item` is not supported on `style`",
        ),
        (
            "e.classList.add();",
            "`add` expects at least 1 argument, found 0",
        ),
        (
            "e.classList.add(s, n);",
            "expected `string`, found `number`",
        ),
        (
            "e.classList.toggle(s, s);",
            "expected `boolean`, found `string`",
        ),
        (
            "e.classList.contains(s, s);",
            "`contains` expects 1 argument, found 2",
        ),
        (
            "e.style.setProperty(s);",
            "`setProperty` expects 2 arguments, found 1",
        ),
        (
            "e.style.colour = s;",
            "style property `colour` is not supported",
        ),
        (
            "s = e.style.colour;",
            "style property `colour` is not supported",
        ),
        (
            "e.style.color += s;",
            "a style property can only be assigned with `=`",
        ),
        ("e.style.width = n;", "expected `string`, found `number`"),
        (
            "const x: HTMLElement = e.querySelector(s);",
            "expected `HTMLElement`, found `HTMLElement | null`",
        ),
        (
            "e.querySelector();",
            "`querySelector` expects 1 argument, found 0",
        ),
        (
            "document.querySelector(n);",
            "expected `string`, found `number`",
        ),
        (
            "const c: string = e.classList;",
            "property `classList` is not supported on `HTMLElement`",
        ),
    ] {
        let messages: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, [message], "{body}");
    }
    expect_accepted(
        "class Look { style: string = \"a\"; classList: string[] = []; }\n\
         function f(e: HTMLElement, s: string, look: Look, maybe: HTMLInputElement | null): void {\n\
           e.classList.add(s, \"b\"); e.classList.remove(s); const on: boolean = e.classList.toggle(s) && e.classList.toggle(s, true) && e.classList.contains(s);\n\
           e.style.color = s; e.style.setProperty(s, s); e.style.removeProperty(s); const v: string = e.style.color + e.style.getPropertyValue(s);\n\
           const a: HTMLElement | null = e.querySelector(s); const b: HTMLInputElement | null = document.querySelector(s);\n\
           maybe = e.querySelector(s); const c: HTMLElement | null = e.querySelector(\"input\"); const d: HTMLInputElement | null = e.querySelector(\"input\");\n\
           look.style = s; look.classList.push(look.style);\n\
         }",
    );
}

#[test]
fn timers_and_events_are_checked() {
    let source =
        |body: &str| format!("function f(e: HTMLElement, s: string, n: number): void {{ {body} }}");
    for (body, message) in [
        (
            "setTimeout();",
            "`setTimeout` expects 1 to 2 arguments, found 0",
        ),
        (
            "setInterval((): void => {}, s);",
            "expected `number`, found `string`",
        ),
        ("setTimeout(n);", "expected `() => void`, found `number`"),
        (
            "setTimeout((): number => n);",
            "expected `() => void`, found `() => number`",
        ),
        (
            "clearTimeout();",
            "`clearTimeout` expects 1 argument, found 0",
        ),
        ("clearInterval(s);", "expected `number`, found `string`"),
        ("n = clearTimeout(n);", "this call does not return a value"),
        (
            "e.addEventListener(\"submit\", (event: SubmitEvent): void => { event.preventDefault(1); });",
            "`preventDefault` expects 0 arguments, found 1",
        ),
        (
            "e.addEventListener(\"submit\", (event: SubmitEvent): void => { s = event.type; });",
            "property `type` is not supported on `SubmitEvent`",
        ),
        (
            "e.addEventListener(\"submit\", (event: KeyboardEvent): void => {});",
            "expected `(SubmitEvent) => void`, found `(KeyboardEvent) => void`",
        ),
    ] {
        let messages: Vec<String> = errors(&source(body))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(messages, [message], "{body}");
    }
    expect_accepted(
        "function setup(done: () => void): number { return setTimeout(done, 5); }\n\
         function f(e: HTMLElement, i: i32): void {\n\
           const a: number = setTimeout((): void => {}); const b: number = setInterval((): void => {}, i);\n\
           clearTimeout(a); clearInterval(b); setup((): void => clearTimeout(a));\n\
           e.addEventListener(\"submit\", (event: SubmitEvent): void => event.preventDefault());\n\
           e.addEventListener(\"submit\", (): void => {});\n\
           e.addEventListener(\"keydown\", (event: KeyboardEvent): void => { event.preventDefault(); });\n\
         }",
    );
}
