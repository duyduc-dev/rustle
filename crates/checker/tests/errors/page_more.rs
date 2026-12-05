//! The page (more).

use super::errors;
use super::expect_accepted;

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

#[test]
fn many_children_and_the_body() {
    expect_accepted(
        "function f(a: HTMLElement, b: HTMLInputElement): void {\n\
           document.body.append(a, b); a.prepend(b); a.replaceChildren(); a.append();\n\
           const body: HTMLElement = document.body;\n\
           body.classList.add(\"x\");\n\
         }",
    );
    let messages: Vec<String> =
        errors("function f(a: HTMLElement): void { a.append(\"text\"); a.prepend(1); }")
            .into_iter()
            .map(|e| e.message)
            .collect();
    assert_eq!(
        messages,
        [
            "expected `HTMLElement`, found `string`",
            "expected `HTMLElement`, found `number`"
        ]
    );
}

#[test]
fn flags_and_other_element_types() {
    expect_accepted(
        "function f(b: HTMLButtonElement, form: HTMLFormElement, d: HTMLDivElement, i: HTMLInputElement): void {\n\
           b.disabled = true; b.hidden = !b.hidden; form.hidden = b.disabled;\n\
           i.disabled = d.hidden; const e: HTMLElement = b; const s: HTMLSpanElement = e;\n\
         }",
    );
    let messages: Vec<String> = errors("function f(b: HTMLElement): void { b.disabled = 1; }")
        .into_iter()
        .map(|e| e.message)
        .collect();
    assert_eq!(messages, ["expected `boolean`, found `number`"]);
}

#[test]
fn siblings_and_copies() {
    expect_accepted(
        "function f(a: HTMLElement, b: HTMLInputElement): void {\n\
           a.after(b); a.before(a, b); a.after(); a.before();\n\
           const c: HTMLElement = a.cloneNode(true) as HTMLElement;\n\
           const d: HTMLInputElement = b.cloneNode() as HTMLInputElement;\n\
           const e = a.cloneNode(false); e.textContent = \"x\"; d.value = \"y\"; c.after(e);\n\
         }",
    );
    let messages: Vec<String> =
        errors("function f(a: HTMLElement): void { a.cloneNode(1); a.cloneNode(true, false); a.after(\"x\"); }")
            .into_iter()
            .map(|e| e.message)
            .collect();
    assert_eq!(messages.len(), 3, "{messages:?}");
}

#[test]
fn navigating_the_page() {
    expect_accepted(
        "function f(a: HTMLElement): void {\n\
           const n: number = a.childElementCount;\n\
           const kids: HTMLElement[] = a.children;\n\
           for (const k of a.children) { k.hidden = true; }\n\
           const first: HTMLElement | null = a.firstElementChild;\n\
           for (let e = a.firstElementChild; e !== null; e = e.nextElementSibling) { e.hidden = false; }\n\
           const last = a.lastElementChild ?? a; const prev = last.previousElementSibling;\n\
         }",
    );
    for (body, message) in [
        ("a.children = [];", "`children` cannot be assigned"),
        (
            "a.childElementCount = 1;",
            "`childElementCount` cannot be assigned",
        ),
        (
            "a.nextElementSibling = a;",
            "`nextElementSibling` cannot be assigned",
        ),
    ] {
        let found: Vec<String> = errors(&format!("function f(a: HTMLElement): void {{ {body} }}"))
            .into_iter()
            .map(|e| e.message)
            .collect();
        assert_eq!(found, [message], "{body}");
    }
}

#[test]
fn inserting_html() {
    expect_accepted(
        "function f(a: HTMLElement): void { a.insertAdjacentHTML(\"beforeend\", \"<b>x</b>\"); }",
    );
    let found: Vec<String> =
        errors("function f(a: HTMLElement): void { a.insertAdjacentHTML(\"beforeend\"); }")
            .into_iter()
            .map(|e| e.message)
            .collect();
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn storage_takes_and_gives_text() {
    expect_accepted(
        "function f(): void {\n\
           localStorage.setItem(\"a\", \"b\"); sessionStorage.removeItem(\"a\");\n\
           const v: string | null = localStorage.getItem(\"a\"); localStorage.clear();\n\
         }",
    );
    let found: Vec<String> = errors(
        "function f(): void { localStorage.setItem(\"a\", 1); const n: string = localStorage.getItem(\"a\"); }",
    )
    .into_iter()
    .map(|e| e.message)
    .collect();
    assert_eq!(found.len(), 2, "{found:?}");
}

#[test]
fn measures_are_numbers_to_read() {
    expect_accepted(
        "function f(a: HTMLElement): number {\n\
           const w: number = a.offsetWidth + a.clientHeight + a.scrollTop;\n\
           return w + a.offsetTop + a.offsetLeft + a.offsetHeight + a.clientWidth + a.scrollWidth + a.scrollHeight + a.scrollLeft;\n\
         }",
    );
    let found: Vec<String> = errors("function f(a: HTMLElement): void { a.offsetWidth = 5; }")
        .into_iter()
        .map(|e| e.message)
        .collect();
    assert_eq!(found, ["`offsetWidth` cannot be assigned"]);
}

#[test]
fn a_rectangle_has_eight_numbers() {
    expect_accepted(
        "function f(a: HTMLElement): number {\n\
           const r: DOMRect = a.getBoundingClientRect();\n\
           const all: DOMRect[] = [r, a.getBoundingClientRect()];\n\
           return r.x + r.y + r.width + r.height + r.top + r.right + r.bottom + r.left + all.length;\n\
         }",
    );
    let found: Vec<String> = errors(
        "function f(a: HTMLElement): void { const r = a.getBoundingClientRect(); r.width = 1; const s: string = r.top; r.toJSON(); }",
    )
    .into_iter()
    .map(|e| e.message)
    .collect();
    assert_eq!(found.len(), 3, "{found:?}");
}

#[test]
fn scrolling() {
    expect_accepted(
        "function f(a: HTMLElement): void {\n\
           a.scrollTop = 0; a.scrollLeft = a.scrollLeft + 5; a.scrollIntoView();\n\
         }",
    );
    let found: Vec<String> = errors(
        "function f(a: HTMLElement): void { a.scrollTop += 5; a.scrollIntoView(true); a.scrollTop = \"x\"; a.scrollWidth = 1; }",
    )
    .into_iter()
    .map(|e| e.message)
    .collect();
    assert_eq!(found.len(), 4, "{found:?}");
    assert_eq!(found[0], "`scrollTop` can only be assigned with `=`");
}
