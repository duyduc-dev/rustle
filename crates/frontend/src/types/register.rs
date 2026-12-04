//! Collecting the names of a file's types.

use crate::ast::TypeKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::types::BUILT_IN_TYPES;
use crate::types::RESERVED_TYPES;
use crate::types::RUST_ONLY_TYPES;
use crate::types::is_signature_alias;
use crate::types::kind_tag;
use oxc_ast::ast::{self as js, TSType};

/// A type declaration as `oxc` parsed it.
// `<'a, 'b>` are lifetimes: this only borrows nodes from the parsed tree.
pub(crate) enum TypeSource<'a, 'b> {
    Interface(&'b js::TSInterfaceDeclaration<'a>),
    Alias(&'b js::TSTypeAliasDeclaration<'a>),
    Class(&'b js::Class<'a>),
}

impl<'a, 'b> TypeSource<'a, 'b> {
    /// `<T, U>` after the name, if it has them.
    pub(crate) fn type_parameters(&self) -> Option<&'b js::TSTypeParameterDeclaration<'a>> {
        match self {
            TypeSource::Interface(node) => node.type_parameters.as_deref(),
            TypeSource::Alias(node) => node.type_parameters.as_deref(),
            TypeSource::Class(node) => node.type_parameters.as_deref(),
        }
    }

    pub(crate) fn class(&self) -> Option<&'b js::Class<'a>> {
        match self {
            TypeSource::Class(node) => Some(node),
            _ => None,
        }
    }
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
        let only_names = match source {
            TypeSource::Alias(node) => !matches!(node.type_annotation, TSType::TSTypeLiteral(_)),
            TypeSource::Interface(node) => is_signature_alias(node),
            TypeSource::Class(_) => false,
        };
        // A generic declaration is never written out: only its copies are, and
        // their names are made up.
        let reserved = if only_names || source.type_parameters().is_some() {
            BUILT_IN_TYPES
        } else {
            RESERVED_TYPES
        };
        if reserved.contains(&name) && !RUST_ONLY_TYPES.contains(&name) {
            return Err(self
                .error(id.span, format!("`{name}` is a reserved type name"))
                .with_help("the generated Rust already uses this name: pick another"));
        }
        let parameters = source.type_parameters();
        // A Rust-only name is given up for a type that is written out in Rust: the
        // type is called something else there, as after a clash between two files.
        // A declaration that is not written out (a generic one, or a name for another
        // type) keeps the name it was written with.
        if reserved.as_ptr() == RESERVED_TYPES.as_ptr()
            && RUST_ONLY_TYPES.contains(&name)
            && self.file().own.get(name).is_none_or(|own| own == name)
        {
            // Also when a function of this name has it: that one is not a type.
            let file = self.files[self.current].name.clone();
            let renamed = self.renamed.add(name, self.current + 1, &file);
            self.taken.insert(renamed.clone());
            self.file_mut().own.insert(name.to_string(), renamed);
        }
        let program_name = self.claim(name);
        if let Some(parameters) = parameters {
            self.generic_types
                .insert(program_name.clone(), parameters.params.len());
            let defaults = self.parameter_defaults(parameters)?;
            if defaults.iter().any(Option::is_some) {
                self.generic_defaults.insert(program_name.clone(), defaults);
            }
        }
        if kind == TypeKind::Class && self.function_names.contains(&program_name) {
            return Err(self.error(id.span, format!("`{name}` is declared twice")));
        }
        if self.types.contains_key(&program_name) || self.pending_aliases.contains(&program_name) {
            return Err(self.error(id.span, format!("type `{name}` is declared twice")));
        }
        let file = self.file_mut();
        file.types.insert(name.to_string(), program_name.clone());
        if kind == TypeKind::Class {
            file.values.insert(name.to_string(), program_name.clone());
        }
        let members = match source {
            TypeSource::Alias(node) => match &node.type_annotation {
                TSType::TSTypeLiteral(literal) => Some(&literal.members),
                _ => {
                    self.pending_aliases.insert(program_name);
                    return Ok(());
                }
            },
            TypeSource::Interface(node) if is_signature_alias(node) => {
                self.pending_aliases.insert(program_name);
                return Ok(());
            }
            TypeSource::Interface(node) => Some(&node.body.body),
            TypeSource::Class(_) => None,
        };
        self.types.insert(program_name.clone(), kind);
        let keys = match source {
            TypeSource::Interface(node) => super::keys::interface_keys(node),
            TypeSource::Class(node) => super::keys::class_keys(node),
            TypeSource::Alias(node) => match &node.type_annotation {
                TSType::TSTypeLiteral(literal) => {
                    super::keys::KeyNames::of(super::keys::signature_keys(&literal.members))
                }
                _ => Default::default(),
            },
        };
        self.record_keys(&program_name, keys);
        // Needed before any union is looked at.
        if let Some((field, tag, boolean)) =
            members.and_then(|members| members.iter().find_map(kind_tag))
        {
            if boolean {
                self.tag_booleans.insert(program_name.clone());
            }
            self.tag_fields.insert(program_name.clone(), field);
            self.tags.insert(program_name, tag);
        }
        Ok(())
    }
}
