//! The Rust spelling of a type.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::unions;
use tsrs_checker::typed::{Nothing, Type};

impl Generator {
    pub(crate) fn type_text(&mut self, ty: &Type) -> String {
        let name = match ty {
            Type::Number => "f64",
            Type::I32 => "i32",
            Type::Boolean => "bool",
            Type::String | Type::Text(_) => {
                self.need(Need::Str);
                "Str"
            }
            Type::Array(element, _) => {
                self.need(Need::Array);
                return format!("Array<{}>", self.type_text(element));
            }
            Type::Map(key, value) => {
                self.need(Need::Map);
                let (key, value) = (self.type_text(key), self.type_text(value));
                return format!("Map<{key}, {value}>");
            }
            Type::Record(value, _) => {
                self.need(Need::Record);
                return format!("Record<{}>", self.type_text(value));
            }
            Type::Set(item) => {
                self.need(Need::Set);
                return format!("Set<{}>", self.type_text(item));
            }
            Type::Param(_) | Type::Applied(..) => {
                unreachable!("a generic function or type is copied with concrete types")
            }
            Type::Tuple(items) => {
                self.need(Need::Tuple);
                let items: Vec<String> = items.iter().map(|item| self.type_text(item)).collect();
                // One-item tuples do not exist; two to four need no comma.
                return format!("Tuple<({})>", items.join(", "));
            }
            // A `T | null | undefined` is an `Option` inside an `Option`.
            Type::Nullable(inner, Nothing::Both) => {
                return format!("Option<Option<{}>>", self.type_text(inner));
            }
            Type::Nullable(inner, _) => return format!("Option<{}>", self.type_text(inner)),
            // An object is shared through an `Rc`, like a JS reference.
            Type::Object(name) => {
                self.need(Need::Rc);
                if self.traits.contains_key(name) {
                    return format!("Rc<dyn {}>", rust_name(name));
                }
                return format!("Rc<{}>", rust_name(name));
            }
            Type::Function { params, returns } => {
                self.need(Need::Rc);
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
            Type::Date => {
                self.uses_date = true;
                self.need(Need::JsRuntime);
                "__js::Date"
            }
            Type::RegExp => {
                self.need(Need::JsRuntime);
                "__js::RegExp"
            }
            Type::Error => {
                self.need(Need::Error);
                "Error"
            }
            Type::Enum(name) => {
                if self.enums.get(name).is_some_and(|declared| declared.text) {
                    self.need(Need::Str);
                    "Str"
                } else {
                    "i32"
                }
            }
            Type::WeakRef(target) => match &**target {
                Type::Object(name) => {
                    self.need(Need::Rc);
                    return format!("std::rc::Weak<{}>", rust_name(name));
                }
                _ => {
                    self.page_types.insert("WeakElement");
                    "WeakElement"
                }
            },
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
            Type::Rect => {
                self.page_types.insert("DOMRect");
                "DOMRect"
            }
            Type::SubmitEvent => {
                self.page_types.insert("SubmitEvent");
                "SubmitEvent"
            }
            Type::Void => "()",
            Type::Never => "!",
        };
        name.to_string()
    }
}
