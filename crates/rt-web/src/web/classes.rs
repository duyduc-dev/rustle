//! `element.classList`.

use super::HTMLElement;
use super::call_out;
use super::flush;
use super::str_to_js;
use crate::__rt::Str;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
export function __tsrs_add_class(node, name) { node.classList.add(name); }
export function __tsrs_remove_class(node, name) { node.classList.remove(name); }
export function __tsrs_toggle_class(node, name) { return node.classList.toggle(name); }
export function __tsrs_force_class(node, name, on) { return node.classList.toggle(name, on); }
export function __tsrs_has_class(node, name) { return node.classList.contains(name); }
"#)]
extern "C" {
    // An empty name, or one with a space, is an exception.
    #[wasm_bindgen(catch)]
    fn __tsrs_add_class(node: &web_sys::Element, name: js_sys::JsString) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_remove_class(node: &web_sys::Element, name: js_sys::JsString) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_toggle_class(
        node: &web_sys::Element,
        name: js_sys::JsString,
    ) -> Result<bool, JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_force_class(
        node: &web_sys::Element,
        name: js_sys::JsString,
        on: bool,
    ) -> Result<bool, JsValue>;
    fn __tsrs_has_class(node: &web_sys::Element, name: js_sys::JsString) -> bool;
}

impl HTMLElement {
    /// `element.classList.add(a, b)`. As in JS, a bad name among them means
    /// nothing is added.
    #[track_caller]
    pub fn add_classes(&self, names: &[&Str]) {
        self.check_names(names);
        for name in names {
            flush();
            call_out(|| __tsrs_add_class(&self.node, str_to_js(name)));
        }
    }

    /// `element.classList.remove(a, b)`
    #[track_caller]
    pub fn remove_classes(&self, names: &[&Str]) {
        self.check_names(names);
        for name in names {
            flush();
            call_out(|| __tsrs_remove_class(&self.node, str_to_js(name)));
        }
    }

    /// `element.classList.toggle(name)`: whether the element has it now.
    #[track_caller]
    pub fn toggle_class(&self, name: &Str) -> bool {
        flush();
        call_out(|| __tsrs_toggle_class(&self.node, str_to_js(name)))
    }

    /// `element.classList.toggle(name, on)`
    #[track_caller]
    pub fn force_class(&self, name: &Str, on: bool) -> bool {
        flush();
        call_out(|| __tsrs_force_class(&self.node, str_to_js(name), on))
    }

    /// `element.classList.contains(name)`
    pub fn has_class(&self, name: &Str) -> bool {
        __tsrs_has_class(&self.node, str_to_js(name))
    }

    /// JS checks all the names before it changes anything.
    #[track_caller]
    fn check_names(&self, names: &[&Str]) {
        let space = |unit: &u16| matches!(unit, 0x09 | 0x0A | 0x0C | 0x0D | 0x20);
        for name in names {
            if name.units().is_empty() || name.units().iter().any(space) {
                panic!("a class name cannot be empty or contain a space");
            }
        }
    }
}
