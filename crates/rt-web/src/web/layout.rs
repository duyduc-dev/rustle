//! `offsetWidth`, `clientHeight`, `scrollTop` and the other measures of the layout.

use super::HTMLElement;
use super::call_out;
use super::flush;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
export function __tsrs_measure(node, name) { return node[name]; }
export function __tsrs_scroll_to(node, name, value) { node[name] = value; }
export function __tsrs_scroll_into_view(node) { node.scrollIntoView(); }
export function __tsrs_rect(node) {
  const r = node.getBoundingClientRect();
  return [r.x, r.y, r.width, r.height, r.top, r.right, r.bottom, r.left];
}
"#)]
extern "C" {
    fn __tsrs_measure(node: &web_sys::Element, name: &str) -> f64;
    fn __tsrs_rect(node: &web_sys::Element) -> Vec<f64>;
    #[wasm_bindgen(catch)]
    fn __tsrs_scroll_to(node: &web_sys::Element, name: &str, value: f64) -> Result<(), JsValue>;
    #[wasm_bindgen(catch)]
    fn __tsrs_scroll_into_view(node: &web_sys::Element) -> Result<(), JsValue>;
}

/// What `getBoundingClientRect()` gave at one moment: a copy, as in JS.
#[derive(Clone)]
pub struct DOMRect {
    parts: [f64; 8],
}

impl DOMRect {
    pub fn x(&self) -> f64 {
        self.parts[0]
    }

    pub fn y(&self) -> f64 {
        self.parts[1]
    }

    pub fn width(&self) -> f64 {
        self.parts[2]
    }

    pub fn height(&self) -> f64 {
        self.parts[3]
    }

    pub fn top(&self) -> f64 {
        self.parts[4]
    }

    pub fn right(&self) -> f64 {
        self.parts[5]
    }

    pub fn bottom(&self) -> f64 {
        self.parts[6]
    }

    pub fn left(&self) -> f64 {
        self.parts[7]
    }
}

impl HTMLElement {
    /// `element.scrollTop = value`. Scrolling can run the listeners of the page.
    #[track_caller]
    pub fn set_scroll_top(&self, value: f64) {
        flush();
        call_out(|| __tsrs_scroll_to(&self.node, "scrollTop", value));
    }

    /// `element.scrollLeft = value`
    #[track_caller]
    pub fn set_scroll_left(&self, value: f64) {
        flush();
        call_out(|| __tsrs_scroll_to(&self.node, "scrollLeft", value));
    }

    /// `element.scrollIntoView()`
    #[track_caller]
    pub fn scroll_into_view(&self) {
        flush();
        call_out(|| __tsrs_scroll_into_view(&self.node));
    }

    /// `element.getBoundingClientRect()`
    pub fn bounding_rect(&self) -> DOMRect {
        flush();
        let found = __tsrs_rect(&self.node);
        let mut parts = [0.0; 8];
        parts.copy_from_slice(&found);
        DOMRect { parts }
    }

    /// A number that the layout gives. Text that is waiting to be written is part
    /// of the layout, and the browser lays out again when it is asked.
    fn measure(&self, name: &str) -> f64 {
        flush();
        __tsrs_measure(&self.node, name)
    }

    /// `element.offsetWidth`
    pub fn offset_width(&self) -> f64 {
        self.measure("offsetWidth")
    }

    /// `element.offsetHeight`
    pub fn offset_height(&self) -> f64 {
        self.measure("offsetHeight")
    }

    /// `element.offsetTop`
    pub fn offset_top(&self) -> f64 {
        self.measure("offsetTop")
    }

    /// `element.offsetLeft`
    pub fn offset_left(&self) -> f64 {
        self.measure("offsetLeft")
    }

    /// `element.clientWidth`
    pub fn client_width(&self) -> f64 {
        self.measure("clientWidth")
    }

    /// `element.clientHeight`
    pub fn client_height(&self) -> f64 {
        self.measure("clientHeight")
    }

    /// `element.scrollWidth`
    pub fn scroll_width(&self) -> f64 {
        self.measure("scrollWidth")
    }

    /// `element.scrollHeight`
    pub fn scroll_height(&self) -> f64 {
        self.measure("scrollHeight")
    }

    /// `element.scrollTop`
    pub fn scroll_top(&self) -> f64 {
        self.measure("scrollTop")
    }

    /// `element.scrollLeft`
    pub fn scroll_left(&self) -> f64 {
        self.measure("scrollLeft")
    }
}
