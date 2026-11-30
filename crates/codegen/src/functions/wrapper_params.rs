//! The parameters of the function JavaScript calls.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::text_switch::rust_texts;
use tsrs_checker::typed::{Param, Type};

impl Generator {
    /// How the parameter is written, and the argument made from it.
    pub(crate) fn wrapper_param(&mut self, param: &Param) -> (String, String) {
        let name = rust_name(&param.name);
        // With a default value, JS may leave it out: it is then `None`.
        let value = match param.default {
            Some(_) => "value".to_string(),
            None => name.clone(),
        };
        let (ty, converted) = match &param.ty {
            Type::I32 => {
                self.uses_exact_i32 = true;
                ("f64".to_string(), format!("__exact_i32({value})"))
            }
            Type::String => {
                self.uses_str_from_js = true;
                let converted = format!("__str_from_js({value})");
                ("js_sys::JsString".to_string(), converted)
            }
            Type::Text(texts) => {
                self.uses_str_from_js = true;
                self.uses_one_of = true;
                let texts = rust_texts(texts.iter());
                let converted = format!("__one_of(__str_from_js({value}), {texts})");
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
        (format!("{name}: Option<{ty}>"), argument)
    }
}
