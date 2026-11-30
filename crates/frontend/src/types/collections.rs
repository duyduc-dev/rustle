//! `Map<K, V>` and `Set<T>`.

use crate::ast::Type;
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast as js;
use oxc_span::Span;

impl Lowerer {
    /// The type that `Map` or `Set` with these type arguments stands for.
    pub(crate) fn collection_type(
        &self,
        set: bool,
        span: Span,
        arguments: Option<&js::TSTypeParameterInstantiation>,
    ) -> Lowered<Type> {
        let name = if set { "Set" } else { "Map" };
        let wanted = if set { 1 } else { 2 };
        let params = arguments.map_or(&[][..], |arguments| &arguments.params[..]);
        if params.len() != wanted {
            let example = if set {
                "Set<string>"
            } else {
                "Map<string, i32>"
            };
            let message = format!("`{name}` needs to say what it holds, as in `{example}`");
            return Err(self.error(span, message));
        }
        let key = self.value_type(&params[0])?;
        let usable = matches!(
            key,
            Type::Number
                | Type::I32
                | Type::Boolean
                | Type::String
                | Type::Text(_)
                | Type::Object(_)
        );
        if !usable {
            let part = if set {
                "member of a `Set`"
            } else {
                "key of a `Map`"
            };
            let message = format!("a {part} must be a string, a number, a boolean or an object");
            return Err(self.error(span, message));
        }
        if set {
            return Ok(Type::Set(Box::new(key)));
        }
        let value = self.value_type(&params[1])?;
        Ok(Type::Map(Box::new(key), Box::new(value)))
    }

    /// Is `Map` or `Set` here the built-in one? `true` is for `Set`.
    pub(crate) fn collection_named(&self, name: &str) -> Option<bool> {
        let own = self.find(name).is_some()
            || self.globals.contains_key(name)
            || self.types.contains_key(name)
            || self.function_names.contains(name);
        match name {
            "Map" if !own => Some(false),
            "Set" if !own => Some(true),
            _ => None,
        }
    }
}
