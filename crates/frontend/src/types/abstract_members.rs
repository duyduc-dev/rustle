//! `abstract` methods: signatures a class declares and its subclasses fill in.
//!
//! An abstract class is a base like any other (an interface with the class `__A`
//! behind it), except that nobody can make it. So the class itself is not
//! written out: its methods are only ever the copies that subclasses get, where
//! `this.area()` finds a real `area`.

use crate::ast::type_name;
use crate::ast::{Field, Method, Type, TypeDecl};
use crate::lower::{AbstractDeclared, FunctionKind, Lowered, Lowerer};
use oxc_ast::ast as js;

impl Lowerer {
    /// `abstract area(): number;`: the method with no body.
    pub(crate) fn abstract_method(
        &mut self,
        node: &js::MethodDefinition,
        name: String,
    ) -> Lowered<Method> {
        self.lowering_abstract = true;
        let lowered = self.method(node, name, FunctionKind::Method);
        self.lowering_abstract = false;
        let lowered = lowered?;
        if lowered.function.return_type == Type::Never {
            let message = "an abstract method cannot return `never` yet";
            return Err(self.error(node.span, message));
        }
        if !lowered.function.type_params.is_empty() {
            let message = "an abstract method cannot have type parameters yet";
            return Err(self.error(node.span, message));
        }
        Ok(lowered)
    }

    /// At the end of a class: what it still leaves to its subclasses, and an
    /// error if it is not abstract and leaves something.
    pub(crate) fn leave_abstract(
        &mut self,
        node: &js::Class,
        class: &mut TypeDecl,
        parent: Option<&str>,
        own: AbstractDeclared,
        names: (&str, &str),
    ) -> Lowered<()> {
        let (program_name, written) = names;
        let mut left: AbstractDeclared = parent
            .and_then(|parent| self.abstract_members.get(parent))
            .cloned()
            .unwrap_or_default();
        left.methods.extend(own.methods);
        left.fields.extend(own.fields);
        let mut missing = AbstractDeclared::default();
        for member in left.methods {
            let wanted = &member.method.function;
            let found = class
                .methods
                .iter()
                .find(|m| m.accessor.is_none() && m.function.name == wanted.name);
            let Some(found) = found else {
                missing.methods.push(member);
                continue;
            };
            let same = found.function.return_type == wanted.return_type
                && found.function.params.len() == wanted.params.len()
                && found
                    .function
                    .params
                    .iter()
                    .zip(&wanted.params)
                    .all(|(a, b)| a.ty == b.ty);
            if !same {
                let base = self.renamed.written(&member.origin).to_string();
                let message = format!(
                    "class `{written}` incorrectly extends `{base}`: `{}` does not have the type that `{base}` declares",
                    wanted.name
                );
                return Err(self.error(node.span, message));
            }
        }
        for member in left.fields {
            let wanted = &member.field;
            let Some(found) = class.fields.iter().find(|f| f.name == wanted.name) else {
                missing.fields.push(member);
                continue;
            };
            if found.ty != wanted.ty {
                let base = self.renamed.written(&member.origin).to_string();
                let message = format!(
                    "class `{written}` incorrectly extends `{base}`: property `{}` is `{}`, not `{}`",
                    wanted.name,
                    type_name(&found.ty),
                    type_name(&wanted.ty)
                );
                return Err(self.error(node.span, message));
            }
        }
        if !node.r#abstract {
            let first = missing
                .methods
                .first()
                .map(|m| (&m.origin, &m.method.function.name))
                .or_else(|| missing.fields.first().map(|f| (&f.origin, &f.field.name)));
            if let Some((origin, name)) = first {
                let base = self.renamed.written(origin).to_string();
                let message = format!(
                    "class `{written}` does not implement the abstract member `{name}` of `{base}`"
                );
                return Err(self.error(node.span, message));
            }
        }
        if node.r#abstract {
            self.hidden_classes.insert(class.name.clone());
        }
        self.abstract_members
            .insert(program_name.to_string(), missing);
        Ok(())
    }

    /// What the interface of an abstract class has besides the members it writes
    /// out: the abstract ones that anyone may call or read.
    pub(crate) fn abstract_fields(&self, name: &str, fields: &mut Vec<Field>) {
        let Some(left) = self.abstract_members.get(name) else {
            return;
        };
        for member in &left.methods {
            let function = &member.method.function;
            if member.method.private || fields.iter().any(|f| f.name == function.name) {
                continue;
            }
            fields.push(Field {
                name: function.name.clone(),
                ty: Type::Function {
                    params: function.params.iter().map(|p| p.ty.clone()).collect(),
                    returns: Box::new(function.return_type.clone()),
                },
                pos: function.pos,
                readonly: false,
                private: false,
                initializer: None,
            });
        }
        for member in &left.fields {
            let field = &member.field;
            if !field.private && !fields.iter().any(|f| f.name == field.name) {
                fields.push(field.clone());
            }
        }
    }
}
