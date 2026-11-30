//! Listeners and the keyboard event.

use super::__tsrs_flag;
use super::__tsrs_listen;
use super::__tsrs_prevent_default;
use super::HTMLElement;
use super::WATCHING;
use super::enter;
use super::flush;
use super::leave;
use super::str_from_js;
use crate::__rt::Str;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

impl HTMLElement {
    /// `element.addEventListener(kind, listener)`
    pub fn on(&self, kind: &str, listener: Rc<dyn Fn()>) {
        self.listen(kind, move |_, _| listener());
    }

    /// `element.addEventListener("keydown", (event) => ...)`
    pub fn on_keydown(&self, listener: Rc<dyn Fn(KeyboardEvent)>) {
        self.on_key("keydown", listener);
    }

    /// `element.addEventListener("keyup", (event) => ...)`
    pub fn on_keyup(&self, listener: Rc<dyn Fn(KeyboardEvent)>) {
        self.on_key("keyup", listener);
    }

    fn on_key(&self, kind: &str, listener: Rc<dyn Fn(KeyboardEvent)>) {
        self.listen(kind, move |key, event| {
            listener(KeyboardEvent {
                key: str_from_js(key),
                event,
            });
        });
    }

    /// `element.addEventListener("submit", (event) => ...)`
    pub fn on_submit(&self, listener: Rc<dyn Fn(SubmitEvent)>) {
        self.listen("submit", move |_, event| listener(SubmitEvent { event }));
    }

    // `impl Fn(..)` accepts any closure with this shape.
    fn listen(&self, kind: &str, run: impl Fn(js_sys::JsString, JsValue) + 'static) {
        // From here on, writing the page may run this listener. What was written
        // before must not.
        if matches!(kind, "blur" | "change") {
            flush();
            WATCHING.set(true);
        }
        // A `Closure` is a Rust closure that JavaScript can call. Handing it
        // over with `into_js_value` lets JS free it along with the element.
        // An element it holds, in a part of the page that holds the listener,
        // keeps that part alive: Rust's handle counts as a use.
        let handler = Closure::<dyn Fn(js_sys::JsString, JsValue)>::new(move |key, event| {
            let call = enter();
            run(key, event);
            leave(call);
        });
        __tsrs_listen(&self.node, kind, handler.into_js_value());
    }
}

/// What a `keydown` listener receives.
#[derive(Clone)]
pub struct KeyboardEvent {
    key: Str,
    event: JsValue,
}

impl KeyboardEvent {
    /// `event.key`, such as "a" or "Enter".
    pub fn key(&self) -> Str {
        self.key.clone()
    }

    /// `event.shiftKey`
    pub fn shift_key(&self) -> bool {
        __tsrs_flag(&self.event, "shiftKey")
    }

    /// `event.ctrlKey`
    pub fn ctrl_key(&self) -> bool {
        __tsrs_flag(&self.event, "ctrlKey")
    }

    /// `event.altKey`
    pub fn alt_key(&self) -> bool {
        __tsrs_flag(&self.event, "altKey")
    }

    /// `event.metaKey`
    pub fn meta_key(&self) -> bool {
        __tsrs_flag(&self.event, "metaKey")
    }

    /// `event.repeat`: is the key being held down?
    pub fn repeat(&self) -> bool {
        __tsrs_flag(&self.event, "repeat")
    }

    /// `event.preventDefault()`
    pub fn prevent_default(&self) {
        __tsrs_prevent_default(&self.event);
    }
}

/// What a `submit` listener receives.
#[derive(Clone)]
pub struct SubmitEvent {
    event: JsValue,
}

impl SubmitEvent {
    /// `event.preventDefault()`: without it, the browser leaves the page.
    pub fn prevent_default(&self) {
        __tsrs_prevent_default(&self.event);
    }
}
