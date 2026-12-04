//! An interface or a class as a whole.

use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, Nothing, Type, TypeKind};

impl Checker {
    pub(crate) fn type_declaration(&mut self, declaration: &ast::TypeDecl) -> typed::TypeDecl {
        let is_class = declaration.kind == TypeKind::Class;
        if is_class {
            self.check_implements(declaration);
        } else if declaration.is_trait() {
            self.check_trait(declaration);
        }
        self.class = is_class.then(|| declaration.name.clone());
        let constructor = is_class.then(|| self.constructor(declaration));
        let methods = declaration
            .methods
            .iter()
            // A generic method is checked once for each set of types a call gives.
            .filter(|method| method.function.type_params.is_empty())
            .map(|method| self.function(&method.function))
            .collect();
        self.class = None;
        typed::TypeDecl {
            name: declaration.name.clone(),
            tag: declaration.tag.clone(),
            tag_field: declaration.tag_field.clone(),
            tag_boolean: declaration.tag_boolean,
            line: declaration.pos.line,
            fields: declaration
                .fields
                .iter()
                .map(|field| typed::Field {
                    name: field.name.clone(),
                    // An optional property of a plain object may also not be
                    // there at all, which `console.log` and `...` tell from
                    // `undefined`: it takes a second layer.
                    ty: if !is_class && field.ty.is_undefinable() {
                        Type::Nullable(Box::new(field.ty.clone()), Nothing::Undefined)
                    } else {
                        field.ty.clone()
                    },
                    line: field.pos.line,
                })
                .collect(),
            constructor,
            methods,
            parents: declaration.parents.clone(),
            implements: declaration.implements.clone(),
            implementors: declaration.implementors.clone(),
            error: declaration.error.clone(),
        }
    }
}
