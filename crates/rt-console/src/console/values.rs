//! How each kind of value is copied.

use wasm_bindgen::{JsCast, JsValue};

use super::__tsrs_function;
use super::Copier;
use crate::__rt::{Array, Str};

/// A value that can be printed.
// A `trait` is like a TS interface. `impl Log for f64` below makes numbers
// satisfy it.
pub trait Log {
    fn copy(&self, copier: &mut Copier) -> JsValue;
}

impl Log for f64 {
    fn copy(&self, _: &mut Copier) -> JsValue {
        JsValue::from_f64(*self)
    }
}

impl Log for i32 {
    fn copy(&self, _: &mut Copier) -> JsValue {
        JsValue::from_f64(f64::from(*self))
    }
}

impl Log for bool {
    fn copy(&self, _: &mut Copier) -> JsValue {
        JsValue::from_bool(*self)
    }
}

impl Log for Str {
    fn copy(&self, _: &mut Copier) -> JsValue {
        // The code units are passed a few at a time, which keeps unpaired
        // surrogates.
        self.units()
            .chunks(4096)
            .fold(js_sys::JsString::from(""), |joined, chunk| {
                joined.concat(&js_sys::JsString::from_char_code(chunk))
            })
            .into()
    }
}

/// `null`, written by itself.
pub struct Null;

/// `undefined`, written in the source.
pub struct Undefined;

impl Log for Undefined {
    fn copy(&self, _: &mut Copier) -> JsValue {
        JsValue::UNDEFINED
    }
}

/// A `T | undefined`. An `Option` by itself shows as a `T | null`.
pub struct OrUndefined<T>(pub Option<T>);

impl<T: Log> Log for OrUndefined<T> {
    fn copy(&self, copier: &mut Copier) -> JsValue {
        match &self.0 {
            Some(value) => value.copy(copier),
            None => JsValue::UNDEFINED,
        }
    }
}

impl Log for Null {
    fn copy(&self, _: &mut Copier) -> JsValue {
        JsValue::NULL
    }
}

impl<T: Log> Log for Option<T> {
    fn copy(&self, copier: &mut Copier) -> JsValue {
        match self {
            Some(value) => value.copy(copier),
            None => JsValue::NULL,
        }
    }
}

impl<T: Log + Clone + 'static> Log for Array<T> {
    fn copy(&self, copier: &mut Copier) -> JsValue {
        let items = self.clone();
        let create = || js_sys::Array::new().into();
        copier.shared(self.address(), create, move |copier, target| {
            // `create` made an array.
            let target: &js_sys::Array = target.unchecked_ref();
            for item in items.iter() {
                target.push(&item.copy(copier));
            }
        })
    }
}

/// Stands for a function, which has nothing to show.
pub fn function() -> JsValue {
    __tsrs_function()
}
