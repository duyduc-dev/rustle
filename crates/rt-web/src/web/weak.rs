//! A weak handle to an element: what a listener's closure holds instead of an
//! element, so that the page and the closure do not keep each other alive.
//!
//! An element in the page holds its listeners, and a listener's closure holds the
//! elements it uses. JavaScript cannot free a part of the page while the closure's
//! handle to it counts as a use, and the closure is freed only with that part. So
//! a closure holds a weak handle, and the element that has the listener holds the
//! elements it needs (`keep`), on the JavaScript side where its collector sees
//! them. If the listener can run at all, its element is there, and so is what it
//! needs.

use super::element::HTMLElement;
use super::shim::{__tsrs_deref, __tsrs_keep, __tsrs_weak};
use wasm_bindgen::{JsCast, JsValue};

/// Like a `WeakRef` of an element in JavaScript. Cloning it gives another handle to
/// the same weak reference.
#[derive(Clone)]
pub struct WeakElement {
    reference: JsValue,
}

impl HTMLElement {
    /// A handle that does not keep the element alive.
    pub fn downgrade(&self) -> WeakElement {
        WeakElement {
            reference: __tsrs_weak(&self.node),
        }
    }

    /// Makes this element hold `other` for as long as it lives, as the closure of
    /// its listener does.
    pub fn keep(&self, other: &HTMLElement) {
        __tsrs_keep(&self.node, &other.node);
    }
}

impl WeakElement {
    /// The element, if something still holds it: `weak.deref()`.
    pub fn try_upgrade(&self) -> Option<HTMLElement> {
        __tsrs_deref(&self.reference)
            .dyn_into::<web_sys::Element>()
            .ok()
            .map(HTMLElement::new)
    }

    /// The element again. It is there whenever the listener that holds this
    /// handle runs, since the element with the listener keeps it.
    pub fn upgrade(&self) -> HTMLElement {
        match __tsrs_deref(&self.reference).dyn_into::<web_sys::Element>() {
            Ok(node) => HTMLElement::new(node),
            Err(_) => panic!("an element that a listener holds is gone"),
        }
    }
}
