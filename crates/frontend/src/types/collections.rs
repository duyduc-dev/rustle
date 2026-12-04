//! `Map<K, V>` and `Set<T>`.

use crate::ast::{RecordKey, Type};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast as js;
use oxc_span::{GetSpan, Span};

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
        let key = self.held_type(&params[0])?;
        let usable = matches!(
            key,
            Type::Number
                | Type::I32
                | Type::Boolean
                | Type::String
                | Type::Text(_)
                | Type::Enum(_)
                | Type::Object(_)
                // The copy for each type settles it.
                | Type::Param(_)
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
        let value = self.held_type(&params[1])?;
        Ok(Type::Map(Box::new(key), Box::new(value)))
    }

    /// `WeakRef<T>`, for an object or an element `T`.
    pub(crate) fn weak_type(
        &self,
        span: Span,
        arguments: Option<&js::TSTypeParameterInstantiation>,
    ) -> Lowered<Type> {
        let params = arguments.map_or(&[][..], |arguments| &arguments.params[..]);
        let [target] = params else {
            let message = "`WeakRef` needs to say what it points to, as in `WeakRef<Item>`";
            return Err(self.error(span, message));
        };
        let held = self.value_type(target)?;
        if !matches!(held, Type::Object(_) | Type::Element | Type::Input) {
            let message = "a `WeakRef` holds an object or an element";
            return Err(self.error(target.span(), message));
        }
        Ok(Type::WeakRef(Box::new(held)))
    }

    /// Is `WeakRef` here the built-in one?
    pub(crate) fn weak_named(&self, name: &str) -> bool {
        name == "WeakRef"
            && self.find(name).is_none()
            && !self.has_value(name)
            && !self.has_type(name)
    }

    /// `Record<string, V>`.
    pub(crate) fn record_type(
        &self,
        span: Span,
        arguments: Option<&js::TSTypeParameterInstantiation>,
    ) -> Lowered<Type> {
        let params = arguments.map_or(&[][..], |arguments| &arguments.params[..]);
        let [key, value] = params else {
            let message = "`Record` needs its key and value types, as in `Record<string, i32>`";
            return Err(self.error(span, message));
        };
        let kind = match self.value_type(key)? {
            Type::String => RecordKey::String,
            Type::Number | Type::I32 => RecordKey::Number,
            Type::Enum(name) => RecordKey::Enum(name),
            // `"red" | "green"`: those keys, all of them.
            Type::Text(texts) => {
                let mut keys = texts.clone();
                keys.sort();
                keys.dedup();
                RecordKey::Fixed(keys)
            }
            // `string | number`, which TypeScript allows: it takes both.
            Type::Union(members)
                if members.contains(&Type::String)
                    && members
                        .iter()
                        .all(|m| matches!(m, Type::String | Type::Number | Type::I32)) =>
            {
                RecordKey::String
            }
            _ => {
                let message =
                    "the key of a `Record` must be `string`, `number`, an enum or a union of texts";
                let help = "for other keys use `Map`, or an interface for fixed names";
                return Err(self.error(key.span(), message).with_help(help));
            }
        };
        Ok(Type::Record(Box::new(self.held_type(value)?), kind))
    }

    /// Is `Map` or `Set` here the built-in one? `true` is for `Set`.
    pub(crate) fn collection_named(&self, name: &str) -> Option<bool> {
        let own = self.find(name).is_some() || self.has_value(name) || self.has_type(name);
        match name {
            "Map" if !own => Some(false),
            "Set" if !own => Some(true),
            _ => None,
        }
    }
}
