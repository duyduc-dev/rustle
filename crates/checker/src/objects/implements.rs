//! A class that says it `implements` an interface must have what the interface has.

use crate::state::Checker;
use crate::type_name::type_name;
use tsrs_frontend::ast::{self, Type};

impl Checker {
    /// Reports the first thing missing or different, for each interface.
    pub(crate) fn check_implements(&mut self, class: &ast::TypeDecl) {
        for interface in &class.implements {
            if let Some(problem) = self.difference(&class.name, interface) {
                let message = format!(
                    "class `{}` incorrectly implements `{interface}`: {problem}",
                    class.name
                );
                self.fail::<()>(class.pos, message);
            }
        }
    }

    /// What is wrong with `class` as an `interface`, if anything.
    fn difference(&self, class: &str, interface: &str) -> Option<String> {
        let own = &self.types[class];
        for member in &self.types[interface].fields {
            let found = own.fields.iter().find(|field| field.name == member.name);
            let name = &member.name;
            if member.ty.is_undefinable() {
                return Some(format!("optional property `{name}` is not supported yet"));
            }
            if let Type::Function { params, returns } = &member.ty {
                let Some(method) = own.methods.get(name) else {
                    let problem = if found.is_some() || own.accessors.contains_key(name) {
                        format!("`{name}` must be a method")
                    } else {
                        format!("method `{name}` is missing")
                    };
                    return Some(problem);
                };
                let signature = &method.signature;
                if signature.params != *params || signature.return_type != **returns {
                    let had = Type::Function {
                        params: signature.params.clone(),
                        returns: Box::new(signature.return_type.clone()),
                    };
                    let wanted = type_name(&member.ty);
                    return Some(format!("`{name}` is `{}`, not `{wanted}`", type_name(&had)));
                }
                continue;
            }
            let Some(field) = found else {
                let problem = if own.accessors.contains_key(name) {
                    format!("`{name}` must be a field, not a getter or a setter")
                } else {
                    format!("property `{name}` is missing")
                };
                return Some(problem);
            };
            if field.ty != member.ty {
                let (had, wanted) = (type_name(&field.ty), type_name(&member.ty));
                return Some(format!("`{name}` is `{had}`, not `{wanted}`"));
            }
        }
        None
    }
}
