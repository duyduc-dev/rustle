//! `querySelector` and `querySelectorAll`.

use super::HTMLElement;
use super::describe;
use super::document::DOCUMENT;
use super::flush;
use super::str_to_js;
use crate::__rt::Array;
use crate::__rt::Str;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
export function __tsrs_query(root, selector) { return root.querySelector(selector); }
export function __tsrs_query_all(root, selector) { return Array.from(root.querySelectorAll(selector)); }
export function __tsrs_is_input(node) { return node instanceof HTMLInputElement; }
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    fn __tsrs_query(
        root: &JsValue,
        selector: js_sys::JsString,
    ) -> Result<Option<web_sys::Element>, JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_query_all(
        root: &JsValue,
        selector: js_sys::JsString,
    ) -> Result<js_sys::Array, JsValue>;
    fn __tsrs_is_input(node: &web_sys::Element) -> bool;
}

/// `document.querySelector(selector)`
#[track_caller]
pub fn query_selector(selector: &Str) -> Option<HTMLElement> {
    // Taken out first: a stop inside the closure would not know which line of
    // the program called.
    let document = DOCUMENT.with(|document| JsValue::from(document.clone()));
    find(&document, selector)
}

/// `document.querySelector(selector)` where an input is wanted.
#[track_caller]
pub fn query_input(selector: &Str) -> Option<HTMLElement> {
    // `?` returns `None` at once if nothing was found. Calling `input` directly,
    // not through `map`, keeps the line for its stop.
    Some(input(query_selector(selector)?))
}

/// `element as HTMLInputElement`
#[track_caller]
pub fn as_input(element: HTMLElement) -> HTMLElement {
    input(element)
}

/// `document.querySelectorAll(selector)`
#[track_caller]
pub fn query_selector_all(selector: &Str) -> Array<HTMLElement> {
    let document = DOCUMENT.with(|document| JsValue::from(document.clone()));
    find_all(&document, selector)
}

/// `document.querySelectorAll(selector)` where inputs are wanted.
#[track_caller]
pub fn query_input_all(selector: &Str) -> Array<HTMLElement> {
    inputs(query_selector_all(selector))
}

impl HTMLElement {
    #[track_caller]
    pub fn query_selector_all(&self, selector: &Str) -> Array<HTMLElement> {
        find_all(self.node.as_ref(), selector)
    }

    #[track_caller]
    pub fn query_input_all(&self, selector: &Str) -> Array<HTMLElement> {
        inputs(self.query_selector_all(selector))
    }

    /// `element.querySelector(selector)`
    #[track_caller]
    pub fn query_selector(&self, selector: &Str) -> Option<HTMLElement> {
        find(self.node.as_ref(), selector)
    }

    #[track_caller]
    pub fn query_input(&self, selector: &Str) -> Option<HTMLElement> {
        Some(input(self.query_selector(selector)?))
    }
}

#[track_caller]
fn find(root: &JsValue, selector: &Str) -> Option<HTMLElement> {
    // Writing a text removes the elements that were there.
    flush();
    match __tsrs_query(root, str_to_js(selector)) {
        Ok(found) => found.map(HTMLElement::new),
        // The selector is not valid.
        Err(error) => panic!("{}", describe(&error)),
    }
}

#[track_caller]
fn find_all(root: &JsValue, selector: &Str) -> Array<HTMLElement> {
    flush();
    match __tsrs_query_all(root, str_to_js(selector)) {
        Ok(found) => {
            let elements = found
                .iter()
                .map(|node| HTMLElement::new(node.unchecked_into()));
            Array::from_vec(elements.collect())
        }
        Err(error) => panic!("{}", describe(&error)),
    }
}

/// Stops the program unless every element is an input.
#[track_caller]
fn inputs(elements: Array<HTMLElement>) -> Array<HTMLElement> {
    // A loop, not a closure, keeps the line for a stop.
    for element in elements.iter() {
        input(element);
    }
    elements
}

/// Stops the program if the element is not the input it is taken to be.
#[track_caller]
pub(super) fn input(element: HTMLElement) -> HTMLElement {
    if !__tsrs_is_input(&element.node) {
        panic!("the element found is not an <input>");
    }
    element
}
