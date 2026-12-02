//! The parameters of the function JavaScript calls. Those that may be `null` or
//! `undefined` are in `nothing`.

use crate::functions::nothing::typescript;
use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::text_switch::rust_texts;
use tsrs_checker::typed::{Param, Type};

impl Generator {
    /// How the parameter is written, and the argument made from it.
    pub(crate) fn wrapper_param(&mut self, param: &Param) -> (String, String) {
        if let Type::Nullable(inner, nothing) = &param.ty {
            return self.empty_param(param, inner, *nothing);
        }
        if let Type::Array(..) = &param.ty {
            return self.array_param(&param.name, &param.ty);
        }
        let name = rust_name(&param.name);
        if let Some(default) = &param.default {
            // Left out or `undefined` gets the default. `null` is not a value of
            // this type, so it stops, as for the types with `| null`.
            let checked = self.checked_value(&name, &param.ty);
            let argument =
                format!("if {name}.is_undefined() {{ {default}() }} else {{ {checked} }}");
            let declared = format!(
                "#[wasm_bindgen(unchecked_optional_param_type = \"{}\")] ",
                typescript(&param.ty)
            );
            return (format!("{declared}{name}: JsValue"), argument);
        }
        let value = name.clone();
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
        (format!("{name}: {ty}"), converted)
    }
}
