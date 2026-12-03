//! `Date`: the host's own, so that every answer is JavaScript's. A value is a
//! reference, as in JS.

use super::regexp::{call, describe};
use super::strings::{str_from_js, str_to_js};
use crate::__rt::Str;
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone)]
pub struct Date(Rc<JsValue>);

/// `a === b` on two dates: the very same date, not one of the same time.
impl PartialEq for Date {
    fn eq(&self, other: &Date) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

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

    /// The date as the host has it, for `console.log` to show.
    pub fn js_value(&self) -> JsValue {
        (*self.0).clone()
    }

    /// `new Date()`
    pub fn now_date() -> Date {
        Date::build(&[])
    }

    pub fn from_ms(milliseconds: f64) -> Date {
        Date::build(&[JsValue::from_f64(milliseconds)])
    }

    /// `new Date(year, month, ...)`
    pub fn from_parts(parts: &[f64]) -> Date {
        let args: Vec<JsValue> = parts.iter().map(|part| JsValue::from_f64(*part)).collect();
        Date::build(&args)
    }

    pub fn from_text(text: &Str) -> Date {
        Date::build(&[str_to_js(text).into()])
    }

    /// `Date.now()`
    pub fn now() -> f64 {
        js_sys::Date::now()
    }

    /// `Date.UTC(year, month, ...)`
    pub fn utc(parts: &[f64]) -> f64 {
        let args = js_sys::Array::new();
        for part in parts {
            args.push(&JsValue::from_f64(*part));
        }
        let date = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("Date"));
        let date = date.unwrap_or_default();
        let function = js_sys::Reflect::get(&date, &JsValue::from_str("UTC")).unwrap_or_default();
        let function: js_sys::Function = function.unchecked_into();
        function
            .apply(&date, &args)
            .ok()
            .and_then(|time| time.as_f64())
            .unwrap_or(f64::NAN)
    }

    /// `Date.parse(text)`: `NaN` for a text that is no date.
    pub fn parse(text: &Str) -> f64 {
        js_sys::Date::parse(&String::from(str_to_js(text)))
    }

    /// A getter, by its name in JavaScript: `getFullYear` and the like.
    pub fn number(&self, name: &str) -> f64 {
        call(&self.0, name, &[]).as_f64().unwrap_or(f64::NAN)
    }

    /// A setter, by its name in JavaScript: `setHours` and the like. Gives the new
    /// time, which is `NaN` for an invalid date.
    pub fn set(&self, name: &str, args: &[f64]) -> f64 {
        let args: Vec<JsValue> = args.iter().map(|arg| JsValue::from_f64(*arg)).collect();
        call(&self.0, name, &args).as_f64().unwrap_or(f64::NAN)
    }

    /// A method that gives text: `toString`, `toLocaleDateString` and the like. The
    /// host formats it, so the answer is JavaScript's own.
    pub fn text(&self, name: &str, locale: Option<&Str>) -> Str {
        let args: Vec<JsValue> = locale.iter().map(|text| str_to_js(text).into()).collect();
        let text = call(&self.0, name, &args);
        match text.dyn_ref::<js_sys::JsString>() {
            Some(text) => str_from_js(text.clone()),
            None => Str::new(""),
        }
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
