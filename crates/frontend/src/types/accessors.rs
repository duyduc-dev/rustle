//! The methods of a class, among them getters and setters.

use crate::ast::{Accessor, Method};
use crate::lower::{FunctionKind, Lowered, Lowerer};
use oxc_ast::ast::{self as js, PropertyKey, TSAccessibility};
use oxc_span::GetSpan;
use std::collections::HashSet;

impl Lowerer {
    /// A method, to be called `name` in the program.
    pub(crate) fn method(
        &mut self,
        node: &js::MethodDefinition,
        name: String,
        kind: FunctionKind,
    ) -> Lowered<Method> {
        let private = matches!(
            node.accessibility,
            Some(TSAccessibility::Private | TSAccessibility::Protected)
        );
        let mut function = self.function(&node.value, name, false, kind)?;
        function.pos = self.position(node.key.span());
        Ok(Method {
            private,
            accessor: None,
            function,
        })
    }

    /// `get property()` or `set property(value)`. `names` are those of the
    /// class's members, and `accessors` what getters and setters there are.
    pub(crate) fn accessor(
        &mut self,
        node: &js::MethodDefinition,
        names: &mut HashSet<String>,
        accessors: &mut HashSet<(String, bool)>,
    ) -> Lowered<Method> {
        let setter = node.kind == js::MethodDefinitionKind::Set;
        let written = match &node.key {
            PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
            _ => None,
        };
        // The first of the two takes the name.
        let other = written
            .as_ref()
            .is_some_and(|name| accessors.contains(&(name.clone(), !setter)));
        let property = match written.filter(|_| other) {
            Some(name) => name,
            None => self.member_name(&node.key, names)?,
        };
        if !accessors.insert((property.clone(), setter)) {
            let message = format!("`{property}` is declared twice");
            return Err(self.error(node.key.span(), message));
        }
        let params = node.value.params.items.len();
        if params != usize::from(setter) || node.value.params.rest.is_some() {
            let message = if setter {
                "a setter takes one parameter"
            } else {
                "a getter takes no parameters"
            };
            return Err(self.error(node.key.span(), message));
        }
        let param = node.value.params.items.first();
        if param.is_some_and(|param| param.optional || param.initializer.is_some()) {
            let message = "the parameter of a setter cannot be left out";
            return Err(self.error(node.key.span(), message));
        }
        let (name, kind) = if setter {
            // Source names cannot start with `__`.
            let name = format!("__set_{property}");
            let written = format!("set {property}");
            let file = self.file().name.clone();
            self.renamed.add_member(name.clone(), written, file);
            (name, FunctionKind::Setter)
        } else {
            (property.clone(), FunctionKind::Method)
        };
        let mut method = self.method(node, name, kind)?;
        method.accessor = Some(Accessor { property, setter });
        Ok(method)
    }
}
