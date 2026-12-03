//! `abstract` methods: signatures a class declares and its subclasses fill in.
//!
//! An abstract class is a base like any other (an interface with the class `__A`
//! behind it), except that nobody can make it. So the class itself is not
//! written out: its methods are only ever the copies that subclasses get, where
//! `this.area()` finds a real `area`.

use crate::ast::{Field, Method, Type, TypeDecl};
use crate::lower::{AbstractMember, FunctionKind, Lowered, Lowerer};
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
        lowered
    }

    /// At the end of a class: what it still leaves to its subclasses, and an
    /// error if it is not abstract and leaves something.
    pub(crate) fn leave_abstract(
        &mut self,
        node: &js::Class,
        class: &mut TypeDecl,
        parent: Option<&str>,
        own: Vec<AbstractMember>,
        program_name: &str,
        written: &str,
    ) -> Lowered<()> {
        let mut left: Vec<AbstractMember> = parent
            .and_then(|parent| self.abstract_members.get(parent))
            .cloned()
            .unwrap_or_default();
        left.extend(own);
        let mut missing = Vec::new();
        for member in left {
            let wanted = &member.method.function;
            let found = class
                .methods
                .iter()
                .find(|m| m.accessor.is_none() && m.function.name == wanted.name);
            let Some(found) = found else {
                missing.push(member);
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
        if !node.r#abstract
            && let Some(member) = missing.first()
        {
            let base = self.renamed.written(&member.origin).to_string();
            let message = format!(
                "class `{written}` does not implement the abstract member `{}` of `{base}`",
                member.method.function.name
            );
            return Err(self.error(node.span, message));
        }
        if node.r#abstract {
            self.hidden_classes.insert(class.name.clone());
        }
        self.abstract_members
            .insert(program_name.to_string(), missing);
        Ok(())
    }

    /// What the interface of an abstract class has besides the methods it writes
    /// out: the abstract ones that anyone may call.
    pub(crate) fn abstract_fields(&self, name: &str, fields: &mut Vec<Field>) {
        for member in self.abstract_members.get(name).into_iter().flatten() {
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
    }
}
