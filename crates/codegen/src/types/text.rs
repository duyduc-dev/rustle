//! The Rust spelling of a type.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::unions;
use tsrs_checker::typed::Type;

impl Generator {
    pub(crate) fn type_text(&mut self, ty: &Type) -> String {
        let name = match ty {
            Type::Number => "f64",
            Type::I32 => "i32",
            Type::Boolean => "bool",
            Type::String | Type::Text(_) => {
                self.uses_str = true;
                "Str"
            }
            Type::Array(element) => {
                self.uses_array = true;
                return format!("Array<{}>", self.type_text(element));
            }
            Type::Map(key, value) => {
                self.uses_map = true;
                let (key, value) = (self.type_text(key), self.type_text(value));
                return format!("Map<{key}, {value}>");
            }
            Type::Set(item) => {
                self.uses_set = true;
                return format!("Set<{}>", self.type_text(item));
            }
            Type::Nullable(inner) => return format!("Option<{}>", self.type_text(inner)),
            // An object is shared through an `Rc`, like a JS reference.
            Type::Object(name) => {
                self.uses_rc = true;
                return format!("Rc<{}>", rust_name(name));
            }
            Type::Function { params, returns } => {
                self.uses_rc = true;
                let params: Vec<String> = params.iter().map(|ty| self.type_text(ty)).collect();
                let returns = match **returns {
                    Type::Void => String::new(),
                    _ => format!(" -> {}", self.type_text(returns)),
                };
                // `dyn Fn`: any closure or function with this signature.
                return format!("Rc<dyn Fn({}){returns}>", params.join(", "));
            }
            Type::Union(members) => return self.union_type(members),
            Type::Tagged(_) => {
                let members = unions::members_of(ty).expect("a union");
                return self.union_type(&members);
            }
            Type::Element => {
                self.page_types.insert("HTMLElement");
                "HTMLElement"
            }
            Type::Input => {
                self.page_types.insert("HTMLInputElement");
                "HTMLInputElement"
            }
            Type::KeyboardEvent => {
                self.page_types.insert("KeyboardEvent");
                "KeyboardEvent"
            }
            Type::SubmitEvent => {
                self.page_types.insert("SubmitEvent");
                "SubmitEvent"
            }
            Type::Void => "()",
        };
        name.to_string()
    }
}
