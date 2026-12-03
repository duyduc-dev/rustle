//! `Date`: the host's own, so that every answer is JavaScript's. A value is a
//! reference, as in JS.

use super::regexp::{call, describe};
use super::strings::{str_from_js, str_to_js};
use crate::__rt::Str;
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone)]
pub struct Date(Rc<JsValue>);

impl Date {
    fn build(args: &[JsValue]) -> Date {
        let constructor =
            js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("Date")).unwrap_or_default();
        let constructor: js_sys::Function = constructor.unchecked_into();
        let list = js_sys::Array::new();
        for arg in args {
            list.push(arg);
        }
        match js_sys::Reflect::construct(&constructor, &list) {
            Ok(made) => Date(Rc::new(made)),
            Err(error) => panic!("{}", describe(&error)),
        }
    }

    /// `new Date()`
    pub fn now_date() -> Date {
        Date::build(&[])
    }

    pub fn from_ms(milliseconds: f64) -> Date {
        Date::build(&[JsValue::from_f64(milliseconds)])
    }

    pub fn from_text(text: &Str) -> Date {
        Date::build(&[str_to_js(text).into()])
    }

    /// `Date.now()`
    pub fn now() -> f64 {
        js_sys::Date::now()
    }

    /// A getter, by its name in JavaScript: `getFullYear` and the like.
    pub fn number(&self, name: &str) -> f64 {
        call(&self.0, name, &[]).as_f64().unwrap_or(f64::NAN)
    }

    /// `toISOString()`, which JavaScript refuses for an invalid date.
    pub fn iso_string(&self) -> Str {
        let text = call(&self.0, "toISOString", &[]);
        match text.dyn_ref::<js_sys::JsString>() {
            Some(text) => str_from_js(text.clone()),
            None => Str::new(""),
        }
    }
}
