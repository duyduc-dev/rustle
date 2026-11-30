//! Objects: their class names and properties.

use std::rc::Rc;

use wasm_bindgen::JsValue;

use super::__tsrs_object;
use super::__tsrs_set;
use super::Copier;
use super::Log;

/// A property of an object.
pub struct Field {
    name: &'static str,
    value: Box<dyn Log>,
}

pub fn field(name: &'static str, value: impl Log + 'static) -> Field {
    Field {
        name,
        value: Box::new(value),
    }
}

/// The struct of an interface or a class.
pub trait LogObject {
    /// The name of the class, or "" for a plain object.
    const CLASS: &'static str;
    fn fields(&self) -> Vec<Field>;
}

impl<T: LogObject + 'static> Log for Rc<T> {
    fn copy(&self, copier: &mut Copier) -> JsValue {
        let object = Rc::clone(self);
        let address = Rc::as_ptr(self) as usize;
        let create = || __tsrs_object(T::CLASS);
        copier.shared(address, create, move |copier, target| {
            for field in object.fields() {
                let value = field.value.copy(copier);
                __tsrs_set(target, field.name, &value);
            }
        })
    }
}

/// An object that is not shared, such as a keyboard event.
pub fn object(class: &str, fields: Vec<Field>, copier: &mut Copier) -> JsValue {
    let object = __tsrs_object(class);
    for field in fields {
        let value = field.value.copy(copier);
        __tsrs_set(&object, field.name, &value);
    }
    object
}
