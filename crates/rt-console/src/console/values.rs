//! How each kind of value is copied.

use wasm_bindgen::{JsCast, JsValue};

use super::__tsrs_function;
use super::Copier;
use crate::__rt::{Array, Str, Tuple};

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

/// The type of a variable that only ever holds `null`, once it is not `null`:
/// it never is, but the code has to name the type.
impl Log for () {
    fn copy(&self, _: &mut Copier) -> JsValue {
        JsValue::UNDEFINED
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

// A tuple is shown as the JavaScript array it stands for: `[ 1, 'a' ]`.
impl<A: Log + Clone + 'static, B: Log + Clone + 'static> Log for Tuple<(A, B)> {
    fn copy(&self, copier: &mut Copier) -> JsValue {
        let tuple = self.clone();
        let create = || js_sys::Array::new().into();
        copier.shared(self.address(), create, move |copier, target| {
            let target: &js_sys::Array = target.unchecked_ref();
            target.push(&tuple.get_0().copy(copier));
            target.push(&tuple.get_1().copy(copier));
        })
    }
}

impl<A: Log + Clone + 'static, B: Log + Clone + 'static, C: Log + Clone + 'static> Log
    for Tuple<(A, B, C)>
{
    fn copy(&self, copier: &mut Copier) -> JsValue {
        let tuple = self.clone();
        let create = || js_sys::Array::new().into();
        copier.shared(self.address(), create, move |copier, target| {
            let target: &js_sys::Array = target.unchecked_ref();
            target.push(&tuple.get_0().copy(copier));
            target.push(&tuple.get_1().copy(copier));
            target.push(&tuple.get_2().copy(copier));
        })
    }
}

impl<A, B, C, D> Log for Tuple<(A, B, C, D)>
where
    A: Log + Clone + 'static,
    B: Log + Clone + 'static,
    C: Log + Clone + 'static,
    D: Log + Clone + 'static,
{
    fn copy(&self, copier: &mut Copier) -> JsValue {
        let tuple = self.clone();
        let create = || js_sys::Array::new().into();
        copier.shared(self.address(), create, move |copier, target| {
            let target: &js_sys::Array = target.unchecked_ref();
            target.push(&tuple.get_0().copy(copier));
            target.push(&tuple.get_1().copy(copier));
            target.push(&tuple.get_2().copy(copier));
            target.push(&tuple.get_3().copy(copier));
        })
    }
}

/// Stands for a function, which has nothing to show.
pub fn function() -> JsValue {
    __tsrs_function()
}
