//! How the types of the program are printed: one `impl` for each.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::types::is_optional_property;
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
            // A value of an interface that classes implement is printed as the class
            // it is, and the interface is a trait, which has no `impl` of this kind.
            if !declaration.is_trait() {
                self.object_log(declaration);
            }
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
        self.json_impls(program);
        // The host's own date, which its console shows as it shows its own.
        if self.uses_date {
            self.log_impl("__js::Date", "_", &["self.js_value()".to_string()]);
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
            let names = [
                "x", "y", "width", "height", "top", "right", "bottom", "left",
            ];
            let fields: Vec<String> = names
                .iter()
                .map(|n| format!("__console::field(\"{n}\", self.{n}())"))
                .collect();
            let rect = [
                format!("let fields = vec![{}];", fields.join(", ")),
                "__console::object(\"DOMRect\", fields, copier)".to_string(),
            ];
            self.log_impl("__web::DOMRect", "copier", &rect);
            let event = ["__console::object(\"SubmitEvent\", Vec::new(), copier)".to_string()];
            self.log_impl("__web::SubmitEvent", "copier", &event);
        }
    }

    /// An interface or class: its properties, in the order declared.
    fn object_log(&mut self, declaration: &TypeDecl) {
        let name = rust_name(&declaration.name);
        // A class shows its name, a plain object none.
        let class = match declaration.constructor {
            // `Box<number>` shows as `Box`, as JavaScript has it.
            Some(_) => {
                let written = self.renamed.written(&declaration.name);
                written.split('<').next().unwrap_or(written)
            }
            None => "",
        }
        .to_string();
        self.line("");
        self.line(&format!("impl __console::LogObject for {name} {{"));
        self.depth += 1;
        self.line(&format!("const CLASS: &'static str = {class:?};"));
        self.line("");
        self.line("fn fields(&self) -> Vec<__console::Field> {");
        self.depth += 1;
        self.logged_fields(declaration);
        self.depth -= 1;
        self.line("}");
        self.depth -= 1;
        self.line("}");
    }

    /// The list of an object's properties, in the order declared.
    fn logged_fields(&mut self, declaration: &TypeDecl) {
        let mut entries = Vec::new();
        // `kind` is not stored in the struct.
        if let Some(tag) = &declaration.tag {
            // `ok: true` is printed as a boolean, not as the text "true".
            let tag = if declaration.tag_boolean {
                tag.clone()
            } else {
                self.need(Need::Str);
                let tag: Vec<u16> = tag.encode_utf16().collect();
                self.string_literal(&tag)
            };
            let field = &declaration.tag_field;
            entries.push((format!("__console::field({field:?}, {tag})"), None));
        }
        for field in &declaration.fields {
            let name = &field.name;
            let read = format!("self.{}.get()", rust_name(name));
            entries.push(if is_optional_property(&field.ty) {
                let entry = format!("__console::field({name:?}, __console::OrUndefined(value))");
                (entry, Some(read))
            } else if field.ty.is_undefinable() {
                let value = format!("__console::OrUndefined({read})");
                (format!("__console::field({name:?}, {value})"), None)
            } else {
                (format!("__console::field({name:?}, {read})"), None)
            });
        }
        if entries.iter().all(|(_, read)| read.is_none()) {
            self.line("vec![");
            self.depth += 1;
            for (entry, _) in entries {
                self.line(&format!("{entry},"));
            }
            self.depth -= 1;
            self.line("]");
            return;
        }
        // A property that is not there is not shown.
        self.line("let mut fields = Vec::new();");
        for (entry, read) in entries {
            match read {
                Some(read) => {
                    self.line(&format!("if let Some(value) = {read} {{"));
                    self.line(&format!("    fields.push({entry});"));
                    self.line("}");
                }
                None => self.line(&format!("fields.push({entry});")),
            }
        }
        self.line("fields");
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
