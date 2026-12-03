//! How `JSON.parse` makes the objects of the program: one `impl FromJson` for each
//! type of object that a `parse` can lead to.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::types::{is_optional_property, read_type};
use tsrs_checker::typed::{Program, Type, TypeDecl};

impl Generator {
    /// The `impl`s for the types that `JSON.parse` makes, and those inside them.
    pub(crate) fn json_impls(&mut self, program: &Program) {
        let mut names: Vec<String> = Vec::new();
        for ty in self.json_targets.clone() {
            reach(&ty, program, &mut names);
        }
        for name in names {
            let declaration = program
                .types
                .iter()
                .find(|declaration| declaration.name == name)
                .expect("a type of the program");
            self.json_object(declaration);
        }
    }

    /// `impl FromJson for Rc<Name>`: the properties are read in the order
    /// declared, so that the first one wrong is the one reported.
    fn json_object(&mut self, declaration: &TypeDecl) {
        self.need(Need::Rc);
        let name = rust_name(&declaration.name);
        self.line("");
        self.line(&format!("impl __console::FromJson for Rc<{name}> {{"));
        self.depth += 1;
        self.line(
            "fn from_json(value: &__console::JsValue) -> Result<Self, __console::Mismatch> {",
        );
        self.depth += 1;
        self.line("__console::expect_object(value)?;");
        if let Some(tag) = &declaration.tag {
            self.line(&format!("__console::expect_kind(value, {tag:?})?;"));
        }
        let mut entries = Vec::new();
        for field in &declaration.fields {
            let stored = self.stored_type(&declaration.name, &field.name);
            let key = &field.name;
            let read = if is_optional_property(&stored) {
                // Not there is `None`. JSON has no `undefined` to make `Some(None)`.
                let inner = match read_type(&stored) {
                    Type::Nullable(inner, _) => inner,
                    other => other,
                };
                let text = self.type_text(inner);
                format!("__console::optional_member::<{text}>(value, {key:?})?.map(Some)")
            } else {
                let text = self.type_text(&stored);
                format!("__console::member::<{text}>(value, {key:?})?")
            };
            let variable = format!("__f_{}", rust_name(key));
            self.line(&format!("let {variable} = {read};"));
            let cell = self.field_cell(&declaration.name, &stored);
            entries.push(format!("{}: {cell}::new({variable})", rust_name(key)));
        }
        let registered = self.gc_types.contains(&declaration.name);
        if registered {
            self.need(Need::Gc);
            entries.push("__slot: __rt::Slot::new()".to_string());
        }
        let made = format!("Rc::new({name} {{ {} }})", entries.join(", "));
        if registered {
            self.line(&format!("Ok(__rt::register({made}))"));
        } else {
            self.line(&format!("Ok({made})"));
        }
        self.depth -= 1;
        self.line("}");
        self.depth -= 1;
        self.line("}");
    }
}

/// The objects that a value of this type is made of, with those inside them.
fn reach(ty: &Type, program: &Program, names: &mut Vec<String>) {
    match ty {
        Type::Object(name) => {
            if names.contains(name) {
                return;
            }
            names.push(name.clone());
            if let Some(declaration) = program.types.iter().find(|d| d.name == *name) {
                for field in &declaration.fields {
                    reach(&field.ty, program, names);
                }
            }
        }
        Type::Array(inner, _) | Type::Nullable(inner, _) | Type::Record(inner, _) => {
            reach(inner, program, names);
        }
        _ => {}
    }
}
