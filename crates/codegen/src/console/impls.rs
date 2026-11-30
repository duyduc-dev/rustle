//! How the types of the program are printed: one `impl` for each.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::unions;
use tsrs_checker::typed::{Program, TypeDecl};

impl Generator {
    /// The `impl`s that `console.log` needs, for all types of the file.
    pub(crate) fn console_impls(&mut self, program: &Program) {
        for declaration in &program.types {
            for field in &declaration.fields {
                self.note_logged(&field.ty);
            }
        }
        for declaration in &program.types {
            self.object_log(declaration);
        }
        let unions: Vec<(String, Vec<String>)> = self
            .unions
            .iter()
            .map(|(name, union)| {
                let variants = union.members.iter().map(unions::variant).collect();
                (name.clone(), variants)
            })
            .collect();
        for (name, variants) in unions {
            self.union_log(&name, &variants);
        }
        for function in self.logged_functions.clone() {
            self.log_impl(&function, "_", &["__console::function()".to_string()]);
        }
        if self.uses_dom {
            let element = ["self.js_value()".to_string()];
            self.log_impl("__web::HTMLElement", "_", &element);
            // Shown with the one property tsrs gives it.
            let event = [
                "let fields = vec![__console::field(\"key\", self.key())];".to_string(),
                "__console::object(\"KeyboardEvent\", fields, copier)".to_string(),
            ];
            self.log_impl("__web::KeyboardEvent", "copier", &event);
            let event = ["__console::object(\"SubmitEvent\", Vec::new(), copier)".to_string()];
            self.log_impl("__web::SubmitEvent", "copier", &event);
        }
    }

    /// An interface or class: its properties, in the order declared.
    fn object_log(&mut self, declaration: &TypeDecl) {
        let name = rust_name(&declaration.name);
        // A class shows its name, a plain object none.
        let class = match declaration.constructor {
            Some(_) => declaration.name.as_str(),
            None => "",
        };
        self.line("");
        self.line(&format!("impl __console::LogObject for {name} {{"));
        self.depth += 1;
        self.line(&format!("const CLASS: &'static str = {class:?};"));
        self.line("");
        self.line("fn fields(&self) -> Vec<__console::Field> {");
        self.depth += 1;
        self.line("vec![");
        self.depth += 1;
        // `kind` is not stored in the struct.
        if let Some(tag) = &declaration.tag {
            self.need(Need::Str);
            let tag: Vec<u16> = tag.encode_utf16().collect();
            let tag = self.string_literal(&tag);
            self.line(&format!("__console::field(\"kind\", {tag}),"));
        }
        for field in &declaration.fields {
            self.line(&format!(
                "__console::field({:?}, self.{}.get()),",
                field.name,
                rust_name(&field.name)
            ));
        }
        self.depth -= 1;
        self.line("]");
        self.depth -= 1;
        self.line("}");
        self.depth -= 1;
        self.line("}");
    }

    fn union_log(&mut self, name: &str, variants: &[String]) {
        let mut body = vec!["match self {".to_string()];
        for variant in variants {
            body.push(format!(
                "    {name}::{variant}(value) => __console::Log::copy(value, copier),"
            ));
        }
        body.push("}".to_string());
        self.log_impl(name, "copier", &body);
    }

    /// `impl Log for <ty>` with this body.
    fn log_impl(&mut self, ty: &str, copier: &str, body: &[String]) {
        self.line("");
        self.line(&format!("impl __console::Log for {ty} {{"));
        self.depth += 1;
        self.line(&format!(
            "fn copy(&self, {copier}: &mut __console::Copier) -> __console::JsValue {{"
        ));
        self.depth += 1;
        for line in body {
            self.line(line);
        }
        self.depth -= 1;
        self.line("}");
        self.depth -= 1;
        self.line("}");
    }
}
