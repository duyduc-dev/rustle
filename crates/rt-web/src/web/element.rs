//! An element of the page.

use std::rc::Rc;

use wasm_bindgen::JsValue;

use super::flush;
use crate::__rt::Same;

/// An element of the page. Cloning it gives another handle to the same element.
// `Rc` is a shared handle, so a clone does not have to ask JavaScript for a new
// reference.
#[derive(Clone)]
pub struct HTMLElement {
    pub(super) node: Rc<web_sys::Element>,
}

// `PartialEq` is what `==` uses.
impl PartialEq for HTMLElement {
    /// `a === b`: the very same element, however it was found.
    fn eq(&self, other: &HTMLElement) -> bool {
        self.node == other.node
    }
}

/// So that `indexOf` and `includes` can look for an element in an array.
impl Same for HTMLElement {
    fn same(&self, other: &HTMLElement) -> bool {
        self == other
    }
}

impl HTMLElement {
    /// The element as JavaScript sees it, with every write made.
    pub fn js_value(&self) -> JsValue {
        flush();
        JsValue::from((*self.node).clone())
    }

    pub(super) fn new(node: web_sys::Element) -> HTMLElement {
        HTMLElement {
            node: Rc::new(node),
        }
    }
}

/// An `<input>`. In Rust it is the same type as any element: only the checker
/// tells them apart.
pub type HTMLInputElement = HTMLElement;
