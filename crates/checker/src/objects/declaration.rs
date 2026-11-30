//! An interface or a class as a whole.

use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, TypeKind};

impl Checker {
    pub(crate) fn type_declaration(&mut self, declaration: &ast::TypeDecl) -> typed::TypeDecl {
        let is_class = declaration.kind == TypeKind::Class;
        self.class = is_class.then(|| declaration.name.clone());
        let constructor = is_class.then(|| self.constructor(declaration));
        let methods = declaration
            .methods
            .iter()
            .map(|method| self.function(&method.function))
            .collect();
        self.class = None;
        typed::TypeDecl {
            name: declaration.name.clone(),
            tag: declaration.tag.clone(),
            line: declaration.pos.line,
            fields: declaration
                .fields
                .iter()
                .map(|field| typed::Field {
                    name: field.name.clone(),
                    ty: field.ty.clone(),
                    line: field.pos.line,
                })
                .collect(),
            constructor,
            methods,
        }
    }
}
