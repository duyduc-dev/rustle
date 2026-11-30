//! Listeners and the keyboard event.

use super::__tsrs_listen;
use super::HTMLElement;
use super::enter;
use super::leave;
use super::str_from_js;
use crate::__rt::Str;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

impl HTMLElement {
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
