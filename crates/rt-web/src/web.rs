//! The browser runtime: DOM elements, listeners, and what happens to them when
//! the program stops.
//!
//! `tsrs build` copies this file into the crates it generates, so it must stay a
//! single file.

use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;

use crate::__rt::Str;

// JavaScript that is shipped next to the Wasm.
#[wasm_bindgen(inline_js = r#"
// Which Wasm instance is running, and whether it has stopped. This is kept in
// JavaScript because it must survive when the instance is replaced.
let instance = 0;
let stopped = false;

export function __tsrs_started() { instance += 1; stopped = false; }
export function __tsrs_stopped() { stopped = true; }

export function __tsrs_listen(target, type, handler) {
  const born = instance;
  target.addEventListener(type, (event) => {
    // A listener made before a stop must not call into Wasm again: its data is
    // in memory that is damaged or gone.
    if (stopped || born !== instance) return;
    try {
      // Only a keyboard event has a key. Other listeners ignore what is passed.
      handler(event.key ?? "");
    } catch (error) {
      // A stop has already reported itself. Anything else, such as too many
      // nested calls, is reported here.
      if (!stopped) {
        stopped = true;
        console.error(`tsrs stopped: a ${type} listener did not finish: ${error}`);
      }
      throw error;
    }
  });
}

export function __tsrs_text(node) { return node.textContent; }
export function __tsrs_set_text(node, text) { node.textContent = text; }
export function __tsrs_remove(node) { node.remove(); }
export function __tsrs_attribute(node, name) { return node.getAttribute(name); }
export function __tsrs_set_attribute(node, name, value) { node.setAttribute(name, value); }
export function __tsrs_remove_attribute(node, name) { node.removeAttribute(name); }
export function __tsrs_value(node) { return node.value; }
export function __tsrs_set_value(node, value) { node.value = value; }
export function __tsrs_checked(node) { return node.checked; }
export function __tsrs_set_checked(node, checked) { node.checked = checked; }
"#)]
extern "C" {
    fn __tsrs_started();
    fn __tsrs_stopped();
    fn __tsrs_listen(target: &web_sys::Element, kind: &str, handler: JsValue);
    fn __tsrs_text(node: &web_sys::Element) -> js_sys::JsString;
    // `catch` turns a JavaScript exception into an `Err`.
    #[wasm_bindgen(catch)]
    fn __tsrs_set_text(node: &web_sys::Element, text: js_sys::JsString) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_remove(node: &web_sys::Element) -> Result<(), JsValue>;
    fn __tsrs_attribute(
        node: &web_sys::Element,
        name: js_sys::JsString,
    ) -> Option<js_sys::JsString>;
    #[wasm_bindgen(catch)]
    fn __tsrs_set_attribute(
        node: &web_sys::Element,
        name: js_sys::JsString,
        value: js_sys::JsString,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_remove_attribute(
        node: &web_sys::Element,
        name: js_sys::JsString,
    ) -> Result<(), JsValue>;
    fn __tsrs_value(node: &web_sys::Element) -> js_sys::JsString;
    #[wasm_bindgen(catch)]
    fn __tsrs_set_value(node: &web_sys::Element, value: js_sys::JsString) -> Result<(), JsValue>;
    fn __tsrs_checked(node: &web_sys::Element) -> bool;
    fn __tsrs_set_checked(node: &web_sys::Element, checked: bool);
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(message: &str);
}

// Values that exist once per thread. A Wasm module has a single thread, so these
// work like module-level variables in TS.
thread_local! {
    /// How many calls into Wasm are under way.
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    /// True while a DOM operation runs that may call back into Wasm.
    static CALLING_OUT: Cell<bool> = const { Cell::new(false) };
    /// A `textContent` that has been assigned but not yet written to the page.
    static PENDING: Cell<Option<(HTMLElement, Str)>> = const { Cell::new(None) };
    static DOCUMENT: web_sys::Document = web_sys::window()
        .and_then(|window| window.document())
        .expect("tsrs DOM code needs a browser page");
}

// ----- Calls into Wasm -----

/// What `enter` found, so that `leave` can put it back.
pub struct Call {
    depth: u32,
    calling_out: bool,
}

/// Every call from JavaScript, an export or a click, starts with this and ends
/// with `leave`.
///
/// A call can be cut off without Rust knowing, for example by the JS engine's
/// limit on nested calls. It never reaches `leave`. A new call may only start
/// inside another one while that one waits for the DOM, so any other overlap
/// means the earlier call was cut off.
pub fn enter() -> Call {
    let mut depth = DEPTH.get();
    let calling_out = CALLING_OUT.replace(false);
    if depth > 0 && !calling_out {
        abandon();
        depth = 0;
    }
    DEPTH.with(|current| {
        current.set(depth + 1);
        // The compiler is not told that a call can be cut off, so nothing
        // obliges it to keep this write. `black_box` asks it to.
        std::hint::black_box(current);
    });
    Call { depth, calling_out }
}

pub fn leave(call: Call) {
    // A call that started inside this one did not finish.
    if DEPTH.get() != call.depth + 1 {
        abandon();
    }
    flush();
    DEPTH.set(call.depth);
    CALLING_OUT.set(call.calling_out);
}

/// A call was cut off: the memory it held is never freed and its work is half
/// done. Like a stop, this ends the page's listeners, and the next call from
/// JavaScript gets a fresh instance.
fn abandon() {
    __tsrs_stopped();
    console_error("tsrs stopped: an earlier call did not finish");
    wasm_bindgen::handler::schedule_reinit();
}

/// Runs when the module is loaded, and again each time it is replaced.
pub fn started() {
    __tsrs_started();
}

/// Runs when the program stops.
pub fn stopped() {
    __tsrs_stopped();
    // JS would already have made the last assignment to `textContent`.
    flush();
}

// ----- The page -----

/// An element of the page. Cloning it gives another handle to the same element.
// `Rc` is a shared handle, so a clone does not have to ask JavaScript for a new
// reference.
#[derive(Clone)]
pub struct HTMLElement {
    node: Rc<web_sys::Element>,
}

// `PartialEq` is what `==` uses.
impl PartialEq for HTMLElement {
    /// `a === b`: the very same element, however it was found.
    fn eq(&self, other: &HTMLElement) -> bool {
        self.node == other.node
    }
}

/// `document.getElementById(id)`
pub fn get_element_by_id(id: &Str) -> Option<HTMLElement> {
    flush();
    let id = String::from_utf16_lossy(id.units());
    let found = DOCUMENT.with(|document| document.get_element_by_id(&id));
    found.map(HTMLElement::new)
}

/// `document.createElement(tag)`
// `track_caller` makes a stop here report the line that called this function.
#[track_caller]
pub fn create_element(tag: &Str) -> HTMLElement {
    let tag = String::from_utf16_lossy(tag.units());
    flush();
    let created = call_out(|| DOCUMENT.with(|document| document.create_element(&tag)));
    HTMLElement::new(created)
}

impl HTMLElement {
    fn new(node: web_sys::Element) -> HTMLElement {
        HTMLElement {
            node: Rc::new(node),
        }
    }

    /// `parent.appendChild(child)`
    #[track_caller]
    pub fn append_child(&self, child: &HTMLElement) {
        flush();
        call_out(|| self.node.append_child(&child.node));
    }

    /// `element.textContent`
    pub fn text_content(&self) -> Str {
        if let Some((element, text)) = PENDING.take() {
            // Not written yet, but this is what the element holds now.
            if Rc::ptr_eq(&element.node, &self.node) {
                let found = text.clone();
                PENDING.set(Some((element, text)));
                return found;
            }
            PENDING.set(Some((element, text)));
            flush();
        }
        str_from_js(__tsrs_text(&self.node))
    }

    /// `element.textContent = text`
    ///
    /// The page is written later: when something else needs the page, or when the
    /// call ends. Assigning the same element many times in a row writes once.
    pub fn set_text_content(&self, text: Str) {
        if let Some((element, earlier)) = PENDING.take()
            && !Rc::ptr_eq(&element.node, &self.node)
        {
            PENDING.set(Some((element, earlier)));
            flush();
        }
        PENDING.set(Some((self.clone(), text)));
    }

    /// `element.remove()`
    #[track_caller]
    pub fn remove(&self) {
        flush();
        // Removing the element that has the focus can run listeners at once.
        call_out(|| __tsrs_remove(&self.node));
    }

    /// `element.getAttribute(name)`
    pub fn get_attribute(&self, name: &Str) -> Option<Str> {
        __tsrs_attribute(&self.node, str_to_js(name)).map(str_from_js)
    }

    /// `element.setAttribute(name, value)`
    #[track_caller]
    pub fn set_attribute(&self, name: &Str, value: Str) {
        flush();
        let (name, value) = (str_to_js(name), str_to_js(&value));
        call_out(|| __tsrs_set_attribute(&self.node, name, value));
    }

    /// `element.removeAttribute(name)`
    #[track_caller]
    pub fn remove_attribute(&self, name: &Str) {
        flush();
        let name = str_to_js(name);
        call_out(|| __tsrs_remove_attribute(&self.node, name));
    }

    /// `element.className`, which is the `class` attribute.
    pub fn class_name(&self) -> Str {
        self.get_attribute(&Str::new("class"))
            .unwrap_or_else(|| Str::new(""))
    }

    #[track_caller]
    pub fn set_class_name(&self, value: Str) {
        self.set_attribute(&Str::new("class"), value);
    }

    /// `element.id`, which is the `id` attribute.
    pub fn id(&self) -> Str {
        self.get_attribute(&Str::new("id"))
            .unwrap_or_else(|| Str::new(""))
    }

    #[track_caller]
    pub fn set_id(&self, value: Str) {
        self.set_attribute(&Str::new("id"), value);
    }

    // The checker allows the next four on an `HTMLInputElement` only.

    /// `input.value`
    pub fn value(&self) -> Str {
        str_from_js(__tsrs_value(&self.node))
    }

    #[track_caller]
    pub fn set_value(&self, value: Str) {
        let value = str_to_js(&value);
        // A file input refuses any value but "".
        call_out(|| __tsrs_set_value(&self.node, value));
    }

    /// `input.checked`
    pub fn checked(&self) -> bool {
        __tsrs_checked(&self.node)
    }

    pub fn set_checked(&self, checked: bool) {
        __tsrs_set_checked(&self.node, checked);
    }

    /// `element.addEventListener(kind, listener)`
    pub fn on(&self, kind: &str, listener: Rc<dyn Fn()>) {
        self.listen(kind, move |_| listener());
    }

    /// `element.addEventListener("keydown", (event) => ...)`
    pub fn on_keydown(&self, listener: Rc<dyn Fn(KeyboardEvent)>) {
        self.listen("keydown", move |key| {
            listener(KeyboardEvent {
                key: str_from_js(key),
            });
        });
    }

    // `impl Fn(..)` accepts any closure with this shape.
    fn listen(&self, kind: &str, run: impl Fn(js_sys::JsString) + 'static) {
        // A `Closure` is a Rust closure that JavaScript can call. Handing it
        // over with `into_js_value` lets JS free it along with the element.
        // An element it holds, in a part of the page that holds the listener,
        // keeps that part alive: Rust's handle counts as a use.
        let handler = Closure::<dyn Fn(js_sys::JsString)>::new(move |key| {
            let call = enter();
            run(key);
            leave(call);
        });
        __tsrs_listen(&self.node, kind, handler.into_js_value());
    }
}

/// An `<input>`. In Rust it is the same type as any element: only the checker
/// tells them apart.
pub type HTMLInputElement = HTMLElement;

/// What a `keydown` listener receives.
#[derive(Clone)]
pub struct KeyboardEvent {
    key: Str,
}

impl KeyboardEvent {
    /// `event.key`, such as "a" or "Enter".
    pub fn key(&self) -> Str {
        self.key.clone()
    }
}

/// Writes the assignment that is waiting, if there is one.
pub fn flush() {
    if let Some((element, text)) = PENDING.take() {
        // Replacing an element's content can run code of custom elements.
        let text = str_to_js(&text);
        call_out(|| __tsrs_set_text(&element.node, text));
    }
}

/// Runs a DOM operation that may call back into Wasm. An exception stops the
/// program, as an uncaught one would in JS.
#[track_caller]
fn call_out<T>(operation: impl FnOnce() -> Result<T, JsValue>) -> T {
    let before = CALLING_OUT.replace(true);
    let result = operation();
    CALLING_OUT.set(before);
    match result {
        Ok(value) => value,
        Err(error) => panic!("{}", describe(&error)),
    }
}

fn describe(error: &JsValue) -> String {
    match error.dyn_ref::<js_sys::Error>() {
        Some(error) => String::from(error.message()),
        None => format!("{error:?}"),
    }
}

fn str_from_js(value: js_sys::JsString) -> Str {
    // The quick conversion turns unpaired surrogates into U+FFFD. Only if that
    // character shows up is the exact, slower copy needed.
    let text = String::from(&value);
    if text.contains('\u{FFFD}') {
        Str::from_units(value.iter().collect())
    } else {
        Str::new(&text)
    }
}

fn str_to_js(value: &Str) -> js_sys::JsString {
    match String::from_utf16(value.units()) {
        Ok(text) => js_sys::JsString::from(text.as_str()),
        // Unpaired surrogates: pass the code units, a limited number per call.
        Err(_) => value
            .units()
            .chunks(4096)
            .fold(js_sys::JsString::from(""), |joined, chunk| {
                joined.concat(&js_sys::JsString::from_char_code(chunk))
            }),
    }
}
