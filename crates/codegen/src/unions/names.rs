//! Names of the enums, their variants and accessors.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::unions::UnionUse;
use std::collections::{BTreeMap, BTreeSet};
use tsrs_checker::typed::Type;

/// The variant holding a member.
pub(crate) fn variant(member: &Type) -> String {
    match member {
        Type::Number => "Number".to_string(),
        Type::I32 => "I32".to_string(),
        Type::String => "String".to_string(),
        Type::Boolean => "Boolean".to_string(),
        Type::Object(name) => rust_name(name),
        _ => unreachable!("only these can be in a union"),
    }
}

/// The method that takes a member out.
pub(crate) fn accessor(member: &Type) -> String {
    match member {
        Type::Object(name) => format!("as_{name}"),
        other => format!("as_{}", variant(other).to_lowercase()),
    }
}

/// How a member is written in the source.
pub(crate) fn written(member: &Type) -> String {
    match member {
        Type::Number => "number".to_string(),
        Type::I32 => "i32".to_string(),
        Type::String => "string".to_string(),
        Type::Boolean => "boolean".to_string(),
        Type::Object(name) => name.clone(),
        _ => unreachable!("only these can be in a union"),
    }
}

/// The member of `members` that a value of type `from` goes into.
pub(crate) fn target<'a>(from: &Type, members: &'a [Type]) -> Option<&'a Type> {
    members.iter().find(|member| *member == from).or_else(|| {
        // An `i32` can be a `number`.
        members
            .iter()
            .find(|member| *from == Type::I32 && **member == Type::Number)
    })
}

impl Generator {
    /// `NumberOrString`, or for objects the name the source gives the union.
    pub(crate) fn enum_name(&self, members: &[Type]) -> String {
        let objects: Vec<&String> = members
            .iter()
            .filter_map(|member| match member {
                Type::Object(name) => Some(name),
                _ => None,
            })
            .collect();
        let named = self
            .union_names
            .iter()
            .find(|(_, known)| known.iter().eq(objects.iter().copied()));
        if !objects.is_empty()
            && let Some((name, _)) = named
        {
            return rust_name(name);
        }
        let variants: Vec<String> = members.iter().map(written).collect();
        if objects.is_empty() {
            // The frontend keeps these names from being used for types.
            let variants: Vec<String> = members.iter().map(variant).collect();
            return variants.join("Or");
        }
        let joined = variants.join("Or");
        let taken = self.tags.contains_key(&joined)
            || self.type_names.contains(&joined)
            || self.union_names.iter().any(|(name, _)| *name == joined);
        // Source names cannot start with `__`.
        if taken { format!("__{joined}") } else { joined }
    }

    /// The name of the enum for a union, which is declared because it is used.
    pub(crate) fn union_type(&mut self, members: &[Type]) -> String {
        let name = self.enum_name(members);
        if members.contains(&Type::String) {
            self.need(Need::Str);
        }
        self.unions.entry(name.clone()).or_insert_with(|| UnionUse {
            members: members.to_vec(),
            accessed: BTreeSet::new(),
            text: false,
            kind: false,
            shared: BTreeMap::new(),
        });
        // The variants of an object union hold objects.
        for member in members {
            if matches!(member, Type::Object(_)) {
                self.need(Need::Rc);
            }
        }
        name
    }

    pub(crate) fn used(&mut self, members: &[Type]) -> &mut UnionUse {
        let name = self.union_type(members);
        self.unions.get_mut(&name).expect("just declared")
    }

    /// The `kind` of an object type, as a `Str`.
    pub(crate) fn tag_text(&mut self, member: &Type) -> String {
        let Type::Object(name) = member else {
            unreachable!("only objects have a kind");
        };
        let tag: Vec<u16> = self.tags[name].encode_utf16().collect();
        self.string_literal(&tag)
    }
}
