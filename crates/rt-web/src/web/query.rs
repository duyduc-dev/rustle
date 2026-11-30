//! `querySelector`.

use super::HTMLElement;
use super::describe;
use super::document::DOCUMENT;
use super::flush;
use super::str_to_js;
use crate::__rt::Str;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
export function __tsrs_query(root, selector) { return root.querySelector(selector); }
export function __tsrs_is_input(node) { return node instanceof HTMLInputElement; }
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    fn __tsrs_query(
        root: &JsValue,
        selector: js_sys::JsString,
    ) -> Result<Option<web_sys::Element>, JsValue>;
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

impl HTMLElement {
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

/// Stops the program if the element is not the input it is taken to be.
#[track_caller]
fn input(element: HTMLElement) -> HTMLElement {
    if !__tsrs_is_input(&element.node) {
        panic!("the element found is not an <input>");
    }
    element
}
