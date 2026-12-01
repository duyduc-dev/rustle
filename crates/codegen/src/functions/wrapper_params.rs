//! The parameters of the function JavaScript calls. Those that may be `null` or
//! `undefined` are in `nothing`.

use crate::functions::nothing::optional_attribute;
use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::text_switch::rust_texts;
use tsrs_checker::typed::{Param, Type};

impl Generator {
    /// How the parameter is written, and the argument made from it.
    /// `by_hand` is set when a parameter with a default value must be declared
    /// optional to TypeScript by an attribute.
    pub(crate) fn wrapper_param(&mut self, param: &Param, by_hand: bool) -> (String, String) {
        if let Type::Nullable(inner, nothing) = &param.ty {
            return self.empty_param(param, inner, *nothing);
        }
        if let Type::Array(..) = &param.ty {
            return self.array_param(&param.name, &param.ty);
        }
        let name = rust_name(&param.name);
        // With a default value, JS may leave it out: it is then `None`.
        let value = match param.default {
            Some(_) => "value".to_string(),
            None => name.clone(),
        };
        let (ty, converted) = match &param.ty {
            Type::I32 => {
                self.need(Need::ExactI32);
                ("f64".to_string(), format!("__exact_i32({value})"))
            }
            Type::String => {
                self.need(Need::JsRuntime);
                let converted = format!("__js::argument({value})");
                ("js_sys::JsString".to_string(), converted)
            }
            Type::Text(texts) => {
                self.need(Need::JsRuntime);
                self.need(Need::OneOf);
                let texts = rust_texts(texts.iter());
                let converted = format!("__one_of(__js::argument({value}), {texts})");
                ("js_sys::JsString".to_string(), converted)
            }
            other => (self.type_text(other), value.clone()),
        };
        let Some(default) = &param.default else {
            return (format!("{name}: {ty}"), converted);
        };
        let argument = if converted == value {
            format!("{name}.unwrap_or_else({default})")
        } else {
            format!("match {name} {{ Some(value) => {converted}, None => {default}() }}")
        };
        let declared = if by_hand {
            optional_attribute(&param.ty)
        } else {
            String::new()
        };
        (format!("{declared}{name}: Option<{ty}>"), argument)
    }
}
