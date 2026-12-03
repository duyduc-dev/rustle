//! What JavaScript passes and receives where a value may be `null` or
//! `undefined`. wasm-bindgen's own `Option` takes either of the two for `None`,
//! so these pass a `JsValue`, which keeps them apart.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::text_switch::rust_texts;
use tsrs_checker::typed::{Access, Function, Nothing, Param, Type};

impl Generator {
    /// Tells wasm-bindgen the export's name, and the TypeScript type of a result
    /// that it would otherwise declare as `any`.
    pub(crate) fn export_attribute(&mut self, function: &Function) {
        let returns = match &function.return_type {
            ty @ (Type::Nullable(..) | Type::Array(..)) => {
                format!(", unchecked_return_type = \"{}\"", typescript(ty))
            }
            _ => String::new(),
        };
        let name = &function.name;
        self.line(&format!("#[wasm_bindgen(js_name = \"{name}\"{returns})]"));
    }

    /// How a `T | null` or `T | undefined` parameter is written, and the
    /// argument made from it. Only the one named in its type counts as empty:
    /// anything else must be a `T`, or the program stops.
    pub(crate) fn empty_param(
        &mut self,
        param: &Param,
        inner: &Type,
        nothing: Nothing,
    ) -> (String, String) {
        let name = rust_name(&param.name);
        let value = format!("Some({})", self.checked_value(&name, inner));
        let attribute = if param.default.is_some() {
            optional_attribute(&param.ty)
        } else {
            format!(
                "#[wasm_bindgen(unchecked_param_type = \"{}\")] ",
                typescript(&param.ty)
            )
        };
        let mut argument = String::new();
        // Left out, or passed as `undefined`, JavaScript uses the default value.
        if let Some(default) = &param.default {
            argument.push_str(&format!("if {name}.is_undefined() {{ {default}() }} else "));
        }
        match (nothing, &param.default) {
            (Nothing::Null, _) => argument.push_str(&format!(
                "if {name}.is_null() {{ None }} else {{ {value} }}"
            )),
            (Nothing::Undefined, None) => argument.push_str(&format!(
                "if {name}.is_undefined() {{ None }} else {{ {value} }}"
            )),
            (Nothing::Undefined, Some(_)) => argument.push_str(&format!("{{ {value} }}")),
            // Outer `None` is `undefined`, `Some(None)` is `null`.
            (Nothing::Both, _) => argument.push_str(&format!(
                "if {name}.is_undefined() {{ None }} else if {name}.is_null() {{ Some(None) }} else {{ Some({value}) }}"
            )),
        }
        (format!("{attribute}{name}: JsValue"), argument)
    }

    /// The `T` in the `JsValue` called `name`, checked.
    pub(crate) fn checked_value(&mut self, name: &str, ty: &Type) -> String {
        let string = format!("__js::argument({name}.unchecked_into())");
        match ty {
            Type::Number => {
                self.need(Need::JsNumber);
                format!("__js_number({name})")
            }
            Type::I32 => {
                self.need(Need::JsNumber);
                self.need(Need::ExactI32);
                format!("__exact_i32(__js_number({name}))")
            }
            Type::Boolean => {
                self.need(Need::JsBoolean);
                format!("__js_boolean({name})")
            }
            Type::Text(texts) => {
                self.need(Need::JsRuntime);
                self.need(Need::OneOf);
                format!("__one_of({string}, {})", rust_texts(texts.iter()))
            }
            // The checker lets no other type cross but `string`.
            _ => {
                self.need(Need::JsRuntime);
                string
            }
        }
    }

    /// Turns the `Option` that `call` gives into what JavaScript receives.
    pub(crate) fn empty_result(&mut self, call: String, inner: &Type, nothing: Nothing) -> String {
        let value = if inner.is_string() {
            self.need(Need::JsRuntime);
            "__js::str_to_js(&value).into()"
        } else {
            "JsValue::from(value)"
        };
        if nothing == Nothing::Both {
            return format!(
                "match {call} {{ Some(Some(value)) => {value}, Some(None) => JsValue::NULL, None => JsValue::UNDEFINED }}"
            );
        }
        let empty = match nothing {
            Nothing::Null => "JsValue::NULL",
            _ => "JsValue::UNDEFINED",
        };
        format!("match {call} {{ Some(value) => {value}, None => {empty} }}")
    }
}

/// Declares a parameter that JavaScript may leave out.
pub(crate) fn optional_attribute(ty: &Type) -> String {
    let mut written = typescript(ty);
    // wasm-bindgen's own declaration of an `Option` adds this.
    if !matches!(ty, Type::Nullable(..)) {
        written.push_str(" | null");
    }
    format!("#[wasm_bindgen(unchecked_optional_param_type = \"{written}\")] ")
}

/// The TypeScript type that wasm-bindgen's declarations give the value.
pub(crate) fn typescript(ty: &Type) -> String {
    match ty {
        Type::Array(item, Access::Full) => format!("{}[]", typescript(item)),
        Type::Array(item, Access::ReadOnly) => format!("readonly {}[]", typescript(item)),
        Type::Nullable(inner, nothing) => format!("{} | {}", typescript(inner), nothing.word()),
        Type::Number | Type::I32 => "number".to_string(),
        Type::Boolean => "boolean".to_string(),
        _ => "string".to_string(),
    }
}
