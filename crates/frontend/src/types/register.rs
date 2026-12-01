//! Collecting the names of a file's types.

use crate::ast::TypeKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::types::BUILT_IN_TYPES;
use crate::types::RESERVED_TYPES;
use crate::types::kind_tag;
use oxc_ast::ast::{self as js, TSType};

/// A type declaration as `oxc` parsed it.
// `<'a, 'b>` are lifetimes: this only borrows nodes from the parsed tree.
pub(crate) enum TypeSource<'a, 'b> {
    Interface(&'b js::TSInterfaceDeclaration<'a>),
    Alias(&'b js::TSTypeAliasDeclaration<'a>),
    Class(&'b js::Class<'a>),
}

impl Lowerer {
    /// Records a type's name, before any type is lowered, so that types can refer
    /// to each other in any order.
    pub(crate) fn register_type(&mut self, source: &TypeSource) -> Lowered<()> {
        let (id, kind) = match source {
            TypeSource::Interface(node) => (&node.id, TypeKind::Interface),
            // `type X = { ... }` declares an object type, like an interface.
            // Anything else is another name for a type.
            TypeSource::Alias(node) => (&node.id, TypeKind::Interface),
            TypeSource::Class(node) => {
                let Some(id) = &node.id else {
                    return Err(self.error(node.span, "classes must have a name"));
                };
                (id, TypeKind::Class)
            }
        };
        let name = id.name.as_str();
        self.check_name(name, id.span)?;
        // A name for another type does not appear in the generated Rust, unless
        // it names a union of objects, which is checked once that is known.
        let only_names = matches!(source, TypeSource::Alias(node)
            if !matches!(node.type_annotation, TSType::TSTypeLiteral(_)));
        let reserved = if only_names {
            BUILT_IN_TYPES
        } else {
            RESERVED_TYPES
        };
        if reserved.contains(&name) {
            return Err(self
                .error(id.span, format!("`{name}` is a reserved type name"))
                .with_help("the generated Rust already uses this name: pick another"));
        }
        self.claim(name, id.span)?;
        if kind == TypeKind::Class && self.function_names.contains(name) {
            return Err(self.error(id.span, format!("`{name}` is declared twice")));
        }
        if self.types.contains_key(name) || self.pending_aliases.contains(name) {
            return Err(self.error(id.span, format!("type `{name}` is declared twice")));
        }
        let file = self.file_mut();
        file.types.insert(name.to_string(), name.to_string());
        if kind == TypeKind::Class {
            file.values.insert(name.to_string(), name.to_string());
        }
        let members = match source {
            TypeSource::Alias(node) => match &node.type_annotation {
                TSType::TSTypeLiteral(literal) => Some(&literal.members),
                _ => {
                    self.pending_aliases.insert(name.to_string());
                    return Ok(());
                }
            },
            TypeSource::Interface(node) => Some(&node.body.body),
            TypeSource::Class(_) => None,
        };
        self.types.insert(name.to_string(), kind);
        // Needed before any union is looked at.
        if let Some(tag) = members.and_then(|members| members.iter().find_map(kind_tag)) {
            self.tags.insert(name.to_string(), tag);
        }
        Ok(())
    }
}
