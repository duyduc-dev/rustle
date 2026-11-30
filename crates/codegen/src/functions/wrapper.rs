//! The function JavaScript calls for an export.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::text_switch::rust_texts;
use tsrs_checker::typed::{Function, Type};

impl Generator {
    /// The function JavaScript calls. It records that a call is under way, and
    /// checks and converts values: JS would silently turn 2.5 into 2 for an
    /// `i32`, and `Str` is not a type it knows.
    pub(crate) fn entry_wrapper(&mut self, function: &Function) {
        let converted = function.return_type.is_string()
            || function
                .params
                .iter()
                .any(|param| param.ty == Type::I32 || param.ty.is_string());
        self.line(if converted {
            "// Called from JavaScript: checks and converts the values."
        } else {
            "// Called from JavaScript."
        });
        self.line(&format!("#[wasm_bindgen(js_name = \"{}\")]", function.name));
        let mut params = Vec::new();
        let mut args = Vec::new();
        for param in &function.params {
            let name = rust_name(&param.name);
            match &param.ty {
                Type::I32 => {
                    self.uses_exact_i32 = true;
                    params.push(format!("{name}: f64"));
                    args.push(format!("__exact_i32({name})"));
                }
                Type::String => {
                    self.uses_str_from_js = true;
                    params.push(format!("{name}: js_sys::JsString"));
                    args.push(format!("__str_from_js({name})"));
                }
                Type::Text(texts) => {
                    self.uses_str_from_js = true;
                    self.uses_one_of = true;
                    params.push(format!("{name}: js_sys::JsString"));
                    let texts = rust_texts(texts.iter());
                    args.push(format!("__one_of(__str_from_js({name}), {texts})"));
                }
                other => {
                    params.push(format!("{name}: {}", self.type_text(other)));
                    args.push(name);
                }
            }
        }
        let wrapper = format!("__export_{}", function.name);
        let returns = if function.return_type.is_string() {
            "js_sys::JsString".to_string()
        } else {
            self.type_text(&function.return_type)
        };
        self.signature(true, &wrapper, &params, &function.return_type, &returns);
        // A parameter may share the function's name and would hide it. `self::`
        // means "the item in this module".
        let hidden = function.params.iter().any(|p| p.name == function.name);
        let path = if hidden { "self::" } else { "" };
        let mut call = format!("{path}{}({})", rust_name(&function.name), args.join(", "));
        if function.return_type.is_string() {
            self.uses_str_to_js = true;
            call = format!("__str_to_js(&{call})");
        }
        // In a page, calls can overlap, so each one says which call it is.
        let (enter, leave) = if self.uses_dom {
            ("let __call = __web::enter();", "__web::leave(__call);")
        } else {
            ("__stops::enter();", "__stops::leave();")
        };
        self.depth += 1;
        self.line(enter);
        if function.return_type == Type::Void {
            self.line(&format!("{call};"));
            self.line(leave);
        } else {
            self.line(&format!("let __result = {call};"));
            self.line(leave);
            self.line("__result");
        }
        self.depth -= 1;
        self.line("}");
    }
}
