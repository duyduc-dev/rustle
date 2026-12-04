//! How `JSON.parse` makes the objects of the program: one `impl FromJson` for each
//! type of object that a `parse` can lead to.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::types::{is_optional_property, read_type};
use crate::unions::{members_of, variant};
use tsrs_checker::typed::{Program, Type, TypeDecl};

impl Generator {
    /// The `impl`s for the types that `JSON.parse` makes, and those inside them.
    pub(crate) fn json_impls(&mut self, program: &Program) {
        let mut names: Vec<String> = Vec::new();
        let mut unions: Vec<Type> = Vec::new();
        for ty in self.json_targets.clone() {
            reach(&ty, program, &mut names, &mut unions);
        }
        for union in &unions {
            self.json_union(union);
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

    /// `impl FromJson for TheEnum`: objects are told apart by their `kind`, other
    /// values by what they are.
    fn json_union(&mut self, union: &Type) {
        let members = members_of(union).expect("a union");
        let name = self.union_type(&members);
        self.line("");
        self.line(&format!("impl __console::FromJson for {name} {{"));
        self.depth += 1;
        self.line(
            "fn from_json(value: &__console::JsValue) -> Result<Self, __console::Mismatch> {",
        );
        self.depth += 1;
        if matches!(union, Type::Tagged(_)) {
            let tags: Vec<String> = members
                .iter()
                .map(|member| {
                    let Type::Object(object) = member else {
                        unreachable!("a tagged union holds objects");
                    };
                    // `true` and `false` are written as they are.
                    match self.tag_booleans.contains(object) {
                        true => self.tags[object].clone(),
                        false => format!("{:?}", self.tags[object]),
                    }
                })
                .collect();
            let boolean = members.iter().any(|member| {
                matches!(member, Type::Object(object) if self.tag_booleans.contains(object))
            });
            let field = members
                .iter()
                .find_map(|member| match member {
                    Type::Object(object) => self.tag_fields.get(object),
                    _ => None,
                })
                .map_or("kind", String::as_str);
            let index = if boolean { "flag_index" } else { "kind_index" };
            self.line(&format!(
                "match __console::{index}(value, {field:?}, &[{}])? {{",
                tags.join(", ")
            ));
            self.depth += 1;
            for (at, member) in members.iter().enumerate() {
                let text = self.type_text(member);
                self.line(&format!(
                    "{at} => Ok({name}::{}(<{text} as __console::FromJson>::from_json(value)?)),",
                    variant(member)
                ));
            }
            self.line("_ => unreachable!(),");
            self.depth -= 1;
            self.line("}");
        } else {
            let mut words = Vec::new();
            for member in &members {
                let (test, word) = match member {
                    Type::Number | Type::I32 => ("value.as_f64().is_some()", "a number"),
                    Type::String => ("value.is_string()", "a string"),
                    Type::Boolean => ("value.as_bool().is_some()", "a boolean"),
                    _ => unreachable!("the checker allows only these"),
                };
                let text = self.type_text(member);
                self.line(&format!("if {test} {{"));
                self.line(&format!(
                    "    return Ok({name}::{}(<{text} as __console::FromJson>::from_json(value)?));",
                    variant(member)
                ));
                self.line("}");
                words.push(word);
            }
            self.line(&format!(
                "Err(__console::expected_one_of({:?}, value))",
                words.join(" or ")
            ));
        }
        self.depth -= 1;
        self.line("}");
        self.depth -= 1;
        self.line("}");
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
            let field = &declaration.tag_field;
            if declaration.tag_boolean {
                self.line(&format!(
                    "__console::expect_flag(value, {field:?}, {tag})?;"
                ));
            } else {
                self.line(&format!(
                    "__console::expect_kind(value, {field:?}, {tag:?})?;"
                ));
            }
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
                match self.json_check(inner) {
                    Some(check) => format!(
                        "__console::optional_member_checked::<{text}>(value, {key:?}, {check})?.map(Some)"
                    ),
                    None => {
                        format!("__console::optional_member::<{text}>(value, {key:?})?.map(Some)")
                    }
                }
            } else {
                let text = self.type_text(&stored);
                match self.json_check(&stored) {
                    Some(check) => {
                        format!("__console::member_checked::<{text}>(value, {key:?}, {check})?")
                    }
                    None => format!("__console::member::<{text}>(value, {key:?})?"),
                }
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

/// The objects that a value of this type is made of, with those inside them, and
/// the unions on the way.
fn reach(ty: &Type, program: &Program, names: &mut Vec<String>, unions: &mut Vec<Type>) {
    if let Some(members) = members_of(ty) {
        if unions.contains(ty) {
            return;
        }
        unions.push(ty.clone());
        for member in &members {
            reach(member, program, names, unions);
        }
        return;
    }
    match ty {
        Type::Object(name) => {
            if names.contains(name) {
                return;
            }
            names.push(name.clone());
            if let Some(declaration) = program.types.iter().find(|d| d.name == *name) {
                for field in &declaration.fields {
                    reach(&field.ty, program, names, unions);
                }
            }
        }
        Type::Array(inner, _) | Type::Nullable(inner, _) | Type::Record(inner, _) => {
            reach(inner, program, names, unions);
        }
        Type::Tuple(items) => {
            for item in items {
                reach(item, program, names, unions);
            }
        }
        _ => {}
    }
}
