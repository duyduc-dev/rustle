//! `parentElement`, `closest` and `matches`.

use super::HTMLElement;
use super::describe;
use super::flush;
use super::input;
use super::str_to_js;
use crate::__rt::Array;
use crate::__rt::Str;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
export function __tsrs_parent(node) { return node.parentElement; }
export function __tsrs_first_child(node) { return node.firstElementChild; }
export function __tsrs_last_child(node) { return node.lastElementChild; }
export function __tsrs_next_sibling(node) { return node.nextElementSibling; }
export function __tsrs_previous_sibling(node) { return node.previousElementSibling; }
export function __tsrs_child_count(node) { return node.childElementCount; }
export function __tsrs_children(node) { return Array.from(node.children); }
export function __tsrs_closest(node, selector) { return node.closest(selector); }
export function __tsrs_matches(node, selector) { return node.matches(selector); }
"#)]
extern "C" {
    fn __tsrs_parent(node: &web_sys::Element) -> Option<web_sys::Element>;
    fn __tsrs_first_child(node: &web_sys::Element) -> Option<web_sys::Element>;
    fn __tsrs_last_child(node: &web_sys::Element) -> Option<web_sys::Element>;
    fn __tsrs_next_sibling(node: &web_sys::Element) -> Option<web_sys::Element>;
    fn __tsrs_previous_sibling(node: &web_sys::Element) -> Option<web_sys::Element>;
    fn __tsrs_child_count(node: &web_sys::Element) -> f64;
    fn __tsrs_children(node: &web_sys::Element) -> js_sys::Array;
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

    /// `element.firstElementChild`
    pub fn first_element_child(&self) -> Option<HTMLElement> {
        flush();
        __tsrs_first_child(&self.node).map(HTMLElement::new)
    }

    /// `element.lastElementChild`
    pub fn last_element_child(&self) -> Option<HTMLElement> {
        flush();
        __tsrs_last_child(&self.node).map(HTMLElement::new)
    }

    /// `element.nextElementSibling`
    pub fn next_element_sibling(&self) -> Option<HTMLElement> {
        flush();
        __tsrs_next_sibling(&self.node).map(HTMLElement::new)
    }

    /// `element.previousElementSibling`
    pub fn previous_element_sibling(&self) -> Option<HTMLElement> {
        flush();
        __tsrs_previous_sibling(&self.node).map(HTMLElement::new)
    }

    /// `element.childElementCount`
    pub fn child_element_count(&self) -> f64 {
        flush();
        __tsrs_child_count(&self.node)
    }

    /// `element.children`: the elements inside now. JS gives a collection that
    /// follows the page; this array does not.
    pub fn children(&self) -> Array<HTMLElement> {
        flush();
        let found = __tsrs_children(&self.node);
        Array::from_vec(
            found
                .iter()
                .map(|node| HTMLElement::new(node.unchecked_into()))
                .collect(),
        )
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
