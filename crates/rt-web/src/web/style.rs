//! `element.style`.

use super::HTMLElement;
use super::call_out;
use super::flush;
use super::str_from_js;
use super::str_to_js;
use crate::__rt::Str;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
export function __tsrs_style(node, name) { return node.style[name]; }
export function __tsrs_set_style(node, name, value) { node.style[name] = value; }
export function __tsrs_style_property(node, name) { return node.style.getPropertyValue(name); }
export function __tsrs_set_style_property(node, name, value) { node.style.setProperty(name, value); }
export function __tsrs_remove_style_property(node, name) { node.style.removeProperty(name); }
"#)]
extern "C" {
    fn __tsrs_style(node: &web_sys::Element, name: js_sys::JsString) -> js_sys::JsString;
    #[wasm_bindgen(catch)]
    fn __tsrs_set_style(
        node: &web_sys::Element,
        name: js_sys::JsString,
        value: js_sys::JsString,
    ) -> Result<(), JsValue>;
    fn __tsrs_style_property(node: &web_sys::Element, name: js_sys::JsString) -> js_sys::JsString;
    #[wasm_bindgen(catch)]
    fn __tsrs_set_style_property(
        node: &web_sys::Element,
        name: js_sys::JsString,
        value: js_sys::JsString,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_remove_style_property(
        node: &web_sys::Element,
        name: js_sys::JsString,
    ) -> Result<(), JsValue>;
}

impl HTMLElement {
    /// `element.style.color`
    pub fn style(&self, name: &Str) -> Str {
        str_from_js(__tsrs_style(&self.node, str_to_js(name)))
    }

    /// `element.style.color = value`. As in JS, a value that is not valid is
    /// ignored.
    #[track_caller]
    pub fn set_style(&self, name: &Str, value: &Str) {
        flush();
        call_out(|| __tsrs_set_style(&self.node, str_to_js(name), str_to_js(value)));
    }

    /// `element.style.getPropertyValue(name)`
    pub fn style_property(&self, name: &Str) -> Str {
        str_from_js(__tsrs_style_property(&self.node, str_to_js(name)))
    }

    #[track_caller]
    pub fn set_style_property(&self, name: &Str, value: &Str) {
        flush();
        call_out(|| __tsrs_set_style_property(&self.node, str_to_js(name), str_to_js(value)));
    }

    #[track_caller]
    pub fn remove_style_property(&self, name: &Str) {
        flush();
        call_out(|| __tsrs_remove_style_property(&self.node, str_to_js(name)));
    }
}
