//! `parentElement`, `closest` and `matches`.

use super::HTMLElement;
use super::describe;
use super::flush;
use super::input;
use super::str_to_js;
use crate::__rt::Str;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
export function __tsrs_parent(node) { return node.parentElement; }
export function __tsrs_closest(node, selector) { return node.closest(selector); }
export function __tsrs_matches(node, selector) { return node.matches(selector); }
"#)]
extern "C" {
    fn __tsrs_parent(node: &web_sys::Element) -> Option<web_sys::Element>;
    #[wasm_bindgen(catch)]
    fn __tsrs_closest(
        node: &web_sys::Element,
        selector: js_sys::JsString,
    ) -> Result<Option<web_sys::Element>, JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_matches(node: &web_sys::Element, selector: js_sys::JsString)
    -> Result<bool, JsValue>;
}

impl HTMLElement {
    /// `element.parentElement`
    pub fn parent_element(&self) -> Option<HTMLElement> {
        // Writing a text removes the elements that were there.
        flush();
        __tsrs_parent(&self.node).map(HTMLElement::new)
    }

    /// `element.closest(selector)`: this element or the nearest around it that
    /// the selector names.
    #[track_caller]
    pub fn closest(&self, selector: &Str) -> Option<HTMLElement> {
        flush();
        match __tsrs_closest(&self.node, str_to_js(selector)) {
            Ok(found) => found.map(HTMLElement::new),
            Err(error) => panic!("{}", describe(&error)),
        }
    }

    /// `element.closest(selector)` where an input is wanted.
    #[track_caller]
    pub fn closest_input(&self, selector: &Str) -> Option<HTMLElement> {
        Some(input(self.closest(selector)?))
    }

    /// `element.matches(selector)`
    #[track_caller]
    pub fn matches(&self, selector: &Str) -> bool {
        flush();
        match __tsrs_matches(&self.node, str_to_js(selector)) {
            Ok(found) => found,
            Err(error) => panic!("{}", describe(&error)),
        }
    }
}
