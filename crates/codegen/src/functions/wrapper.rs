//! The function JavaScript calls for an export.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use tsrs_checker::typed::{Function, Type};

impl Generator {
    /// The function JavaScript calls. It records that a call is under way, and
    /// checks and converts values: JS would silently turn 2.5 into 2 for an
    /// `i32`, and `Str` is not a type it knows.
    pub(crate) fn entry_wrapper(&mut self, function: &Function) {
        let nullable = |ty: &Type| matches!(ty, Type::Nullable(..));
        let array = |ty: &Type| matches!(ty, Type::Array(..));
        let converted = function.return_type.is_string()
            || nullable(&function.return_type)
            || array(&function.return_type)
            || function.params.iter().any(|p| {
                p.ty == Type::I32
                    || p.ty.is_string()
                    || nullable(&p.ty)
                    || array(&p.ty)
                    || p.default.is_some()
            });
        self.line(if converted {
            "// Called from JavaScript: checks and converts the values."
        } else {
            "// Called from JavaScript."
        });
        self.export_attribute(function);
        let mut params = Vec::new();
        let mut args = Vec::new();
        for param in &function.params {
            let (written, argument) = self.wrapper_param(param);
            params.push(written);
            args.push(argument);
        }
        let wrapper = format!("__export_{}", function.name);
        let mut returns = match &function.return_type {
            ty if ty.is_string() => "js_sys::JsString".to_string(),
            ty if nullable(ty) || array(ty) => "JsValue".to_string(),
            ty => self.type_text(ty),
        };
        // An error that nothing caught is thrown in the JavaScript that called.
        let throws = self.throwers.contains(&function.name);
        let mut return_type = function.return_type.clone();
        if throws {
            returns = format!("Result<{returns}, JsValue>");
            return_type = Type::Error;
        }
        self.signature(true, &wrapper, &params, &return_type, &returns);
        // A parameter may share the function's name and would hide it. `self::`
        // means "the item in this module".
        let hidden = function.params.iter().any(|p| p.name == function.name);
        let path = if hidden { "self::" } else { "" };
        let outcome = format!("{path}{}({})", rust_name(&function.name), args.join(", "));
        // What the function gives, or the value that it gave inside its `Ok`.
        let mut call = if throws {
            "__value".to_string()
        } else {
            outcome.clone()
        };
        if function.return_type.is_string() {
            self.need(Need::JsRuntime);
            call = format!("__js::str_to_js(&{call})");
        }
        if let Type::Nullable(inner, nothing) = &function.return_type {
            call = self.empty_result(call, inner, *nothing);
        }
        let lending = self.lending(function);
        if let Type::Array(item, _) = &function.return_type {
            call = self.array_result(&call, item, &lending);
        }
        // In a page, calls can overlap, so each one says which call it is.
        let (enter, leave) = if self.uses_dom {
            ("let __call = __web::enter();", "__web::leave(__call);")
        } else {
            ("__stops::enter();", "__stops::leave();")
        };
        self.depth += 1;
        self.line(enter);
        for line in &lending.borrow {
            self.line(line);
        }
        let returns = function.return_type != Type::Void || throws;
        if throws {
            self.need(Need::JsError);
            self.need(Need::JsRuntime);
            self.line(&format!("let __outcome = {outcome};"));
            self.line(&format!(
                "let __result = match __outcome {{ Ok(__value) => Ok({call}), \
                 Err(__error) => Err(__js_error(&__error)) }};"
            ));
        } else if returns {
            self.line(&format!("let __result = {call};"));
        } else {
            self.line(&format!("{call};"));
        }
        for line in lending.give_back() {
            self.line(&line);
        }
        self.line(leave);
        if !self.gc_types.is_empty() {
            // Between calls nothing is half done, and what is not held can be
            // told from what is.
            self.need(Need::Gc);
            // A page does it when any call from JavaScript ends: see
            // `__web::leave`.
            if !self.uses_dom {
                self.line("__rt::collect_if_needed();");
            }
        }
        if returns {
            self.line("__result");
        }
        self.depth -= 1;
        self.line("}");
    }
}
