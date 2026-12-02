//! A class that says it `implements` an interface must have what the interface has.

use crate::state::Checker;
use crate::type_name::type_name;
use tsrs_frontend::ast::{self, Type};

impl Checker {
    /// What an interface that is extended or implemented cannot have yet.
    pub(crate) fn check_trait(&mut self, interface: &ast::TypeDecl) {
        if interface.tag.is_some() {
            let message = "an interface with a `kind` cannot be extended or implemented yet";
            self.fail::<()>(interface.pos, message);
        }
        for field in &interface.fields {
            // Said where it is declared, not again by each interface that inherits it.
            let inherited = interface.parents.iter().any(|parent| {
                self.types[parent]
                    .fields
                    .iter()
                    .any(|have| have.name == field.name)
            });
            if field.ty.is_undefinable() && !inherited {
                let message = format!(
                    "optional property `{}` is not supported in an interface that is extended or implemented yet",
                    field.name
                );
                self.fail::<()>(interface.pos, message);
            }
        }
    }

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
