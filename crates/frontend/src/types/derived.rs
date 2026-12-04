//! `Partial<T>`, `Required<T>`, `Readonly<T>`, `Pick<T, K>` and `Omit<T, K>` of an
//! interface or an object type.
//!
//! Each becomes an interface of a made-up name, `__Derived1`, that is named in the
//! walk of the file (see `inline`), so annotations can refer to it, and gets its
//! members once the interface it comes from has all of its own (`inherit`).

use crate::ast::{Field, Nothing, Type, TypeDecl, TypeKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, TSType, TSTypeName};
use oxc_span::{GetSpan, Span};

/// What a utility type does to the members.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Utility {
    Partial,
    Required,
    Readonly,
    Pick,
    Omit,
    /// `A & B`: the members of every type in it.
    Intersect,
}

impl Utility {
    fn named(name: &str) -> Option<Utility> {
        Some(match name {
            "Partial" => Utility::Partial,
            "Required" => Utility::Required,
            "Readonly" => Utility::Readonly,
            "Pick" => Utility::Pick,
            "Omit" => Utility::Omit,
            _ => return None,
        })
    }

    fn takes_keys(self) -> bool {
        matches!(self, Utility::Pick | Utility::Omit)
    }
}

/// What the type argument was, as the file's walk found it.
#[derive(Clone)]
pub(crate) enum Origin {
    /// A name, which means what it does in this file.
    Named(String),
    /// A type literal or another utility type: it has a name already.
    Made(String),
}

/// A utility type waiting for its interface to have its members.
pub(crate) struct Derived {
    pub(crate) name: String,
    utility: Utility,
    base: Origin,
    /// For `A & B & C`, the types after the first.
    others: Vec<Origin>,
    keys: Vec<String>,
    file: usize,
    span: Span,
}

impl Lowerer {
    /// Names the utility type written here, if it is one.
    pub(crate) fn name_derived(
        &mut self,
        reference: &js::TSTypeReference,
        source: &str,
    ) -> Lowered<()> {
        let TSTypeName::IdentifierReference(id) = &reference.type_name else {
            return Ok(());
        };
        let Some(utility) = Utility::named(id.name.as_str()) else {
            return Ok(());
        };
        let written = id.name.as_str();
        let arguments: Vec<&TSType> = reference
            .type_arguments
            .iter()
            .flat_map(|arguments| arguments.params.iter())
            .collect();
        let wanted = if utility.takes_keys() { 2 } else { 1 };
        if arguments.len() != wanted {
            let message = if utility.takes_keys() {
                format!("`{written}` needs the type and the names, as in `{written}<User, \"id\">`")
            } else {
                format!("`{written}` needs one type, as in `{written}<User>`")
            };
            return Err(self.error(reference.span, message));
        }
        let base = self.origin_of(arguments[0], written)?;
        let keys = if utility.takes_keys() {
            self.key_names(arguments[1])?
        } else {
            Vec::new()
        };
        let text = reference.span.source_text(source);
        let key = format!(
            "{}:{}",
            self.current,
            text.chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
        );
        let name = match self.derived_names.get(&key) {
            Some(name) => name.clone(),
            None => {
                let name = format!("__Derived{}", self.derived_names.len() + 1);
                self.taken.insert(name.clone());
                self.types.insert(name.clone(), TypeKind::Interface);
                let shown = text.split_whitespace().collect::<Vec<_>>().join(" ");
                self.renamed.add_member(name.clone(), shown, String::new());
                self.derived_names.insert(key, name.clone());
                self.derived.push(Derived {
                    name: name.clone(),
                    utility,
                    base,
                    others: Vec::new(),
                    keys,
                    file: self.current,
                    span: reference.span,
                });
                name
            }
        };
        self.file_mut().inline.insert(reference.span.start, name);
        Ok(())
    }

    /// Names `A & B`, an interface with the members of both. The same one for the
    /// same types in any order.
    pub(crate) fn name_intersection(
        &mut self,
        node: &js::TSIntersectionType,
        source: &str,
    ) -> Lowered<()> {
        let mut origins = Vec::new();
        let mut texts = Vec::new();
        for ty in &node.types {
            origins.push(self.origin_of(ty, "&")?);
            texts.push(
                ty.span()
                    .source_text(source)
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>(),
            );
        }
        texts.sort();
        let key = format!("{}:&{}", self.current, texts.join("&"));
        let name = match self.derived_names.get(&key) {
            Some(name) => name.clone(),
            None => {
                let name = format!("__Derived{}", self.derived_names.len() + 1);
                self.taken.insert(name.clone());
                self.types.insert(name.clone(), TypeKind::Interface);
                let text = node.span.source_text(source);
                let shown = text.split_whitespace().collect::<Vec<_>>().join(" ");
                self.renamed.add_member(name.clone(), shown, String::new());
                self.derived_names.insert(key, name.clone());
                let mut origins = origins.into_iter();
                self.derived.push(Derived {
                    name: name.clone(),
                    utility: Utility::Intersect,
                    base: origins.next().expect("an intersection has types"),
                    others: origins.collect(),
                    keys: Vec::new(),
                    file: self.current,
                    span: node.span,
                });
                name
            }
        };
        self.file_mut().inline.insert(intersection_key(node), name);
        Ok(())
    }

    /// The interface a utility type is made from.
    fn origin_of(&self, ty: &TSType, utility: &str) -> Lowered<Origin> {
        match ty {
            TSType::TSTypeReference(reference) => {
                if let Some(name) = self.file().inline.get(&reference.span.start) {
                    return Ok(Origin::Made(name.clone()));
                }
                match (&reference.type_name, &reference.type_arguments) {
                    (TSTypeName::IdentifierReference(id), None) if id.name == "i32" => {
                        Err(self.needs_object(ty.span(), utility, "`i32`"))
                    }
                    (TSTypeName::IdentifierReference(id), None) => {
                        Ok(Origin::Named(id.name.to_string()))
                    }
                    _ => Err(self.needs_object(ty.span(), utility, "this type")),
                }
            }
            TSType::TSTypeLiteral(literal) => match self.file().inline.get(&literal.span.start) {
                Some(name) => Ok(Origin::Made(name.clone())),
                None => Err(self.needs_object(ty.span(), utility, "this type")),
            },
            TSType::TSParenthesizedType(inner) => self.origin_of(&inner.type_annotation, utility),
            other => Err(self.needs_object(other.span(), utility, "this type")),
        }
    }

    fn needs_object(
        &self,
        span: Span,
        utility: &str,
        found: &str,
    ) -> crate::diagnostic::Diagnostic {
        let message = format!("`{utility}` needs an interface or an object type, found {found}");
        self.error(span, message)
    }

    /// `"a"` or `"a" | "b"`: the names that `Pick` and `Omit` take.
    fn key_names(&self, ty: &TSType) -> Lowered<Vec<String>> {
        let mut names = Vec::new();
        let mut pending = vec![ty];
        while let Some(next) = pending.pop() {
            match next {
                TSType::TSUnionType(union) => pending.extend(union.types.iter().rev()),
                TSType::TSParenthesizedType(inner) => pending.push(&inner.type_annotation),
                other => match crate::types::literal_string(other) {
                    Some(name) => names.push(name),
                    None => {
                        let message = "write the names as texts, as in `\"id\" | \"name\"`";
                        return Err(self.error(other.span(), message));
                    }
                },
            }
        }
        Ok(names)
    }

    /// Gives every utility type its members, from the interface it is made of.
    pub(crate) fn resolve_derived(&mut self, types: &mut Vec<TypeDecl>) -> Lowered<()> {
        for derived in std::mem::take(&mut self.derived) {
            self.current = derived.file;
            let base = match &derived.base {
                Origin::Made(name) => name.clone(),
                Origin::Named(written) => match self.type_named(written) {
                    Some(name) => name.to_string(),
                    None => {
                        let message = format!("cannot find type `{written}`");
                        return Err(self.error(derived.span, message));
                    }
                },
            };
            let shown = self.renamed.written(&base).to_string();
            let Some(from) = types.iter().find(|declaration| declaration.name == base) else {
                // An alias of something that is no object.
                return Err(self.needs_object(
                    derived.span,
                    &self.utility_name(&derived),
                    &format!("`{shown}`"),
                ));
            };
            if from.kind != TypeKind::Interface || !from.type_params.is_empty() {
                let what = if from.kind == TypeKind::Class {
                    "a class"
                } else {
                    "generic"
                };
                let message = format!(
                    "`{}` needs an interface or an object type: `{shown}` is {what}",
                    self.utility_name(&derived)
                );
                return Err(self.error(derived.span, message));
            }
            let mut fields = self.derived_fields(&derived, from, &shown)?;
            for other in &derived.others {
                let name = match other {
                    Origin::Made(name) => name.clone(),
                    Origin::Named(written) => match self.type_named(written) {
                        Some(name) => name.to_string(),
                        None => {
                            let message = format!("cannot find type `{written}`");
                            return Err(self.error(derived.span, message));
                        }
                    },
                };
                let Some(more) = types.iter().find(|declaration| declaration.name == name) else {
                    let shown = self.renamed.written(&name).to_string();
                    let message =
                        format!("`&` needs interfaces or object types: `{shown}` is not one");
                    return Err(self.error(derived.span, message));
                };
                if more.kind != TypeKind::Interface || !more.type_params.is_empty() {
                    let shown = self.renamed.written(&name).to_string();
                    let message = format!(
                        "`&` needs interfaces or object types: `{shown}` is a class or generic"
                    );
                    return Err(self.error(derived.span, message));
                }
                for field in &more.fields {
                    match fields.iter().find(|have| have.name == field.name) {
                        Some(have) if have.ty != field.ty => {
                            let message =
                                format!("`{}` has two different types in `&`", field.name);
                            return Err(self.error(derived.span, message));
                        }
                        Some(_) => {}
                        None => fields.push(field.clone()),
                    }
                }
            }
            let declaration = TypeDecl {
                fields,
                name: derived.name.clone(),
                kind: TypeKind::Interface,
                tag: None,
                tag_field: "kind".to_string(),
                tag_boolean: false,
                type_params: Vec::new(),
                bounds: Vec::new(),
                parents: Vec::new(),
                implements: Vec::new(),
                implements_applied: Vec::new(),
                implementors: Vec::new(),
                error: None,
                pos: from.pos,
                constructor: None,
                methods: Vec::new(),
            };
            types.push(declaration);
        }
        Ok(())
    }

    fn utility_name(&self, derived: &Derived) -> String {
        let shown = self.renamed.written(&derived.name);
        shown.split('<').next().unwrap_or(shown).to_string()
    }

    fn derived_fields(
        &self,
        derived: &Derived,
        from: &TypeDecl,
        shown: &str,
    ) -> Lowered<Vec<Field>> {
        let mut fields = from.fields.clone();
        match derived.utility {
            Utility::Partial => {
                for field in &mut fields {
                    field.ty = match std::mem::replace(&mut field.ty, Type::Void) {
                        Type::Nullable(inner, Nothing::Null) => {
                            Type::Nullable(inner, Nothing::Both)
                        }
                        Type::Nullable(inner, nothing) => Type::Nullable(inner, nothing),
                        other => Type::Nullable(Box::new(other), Nothing::Undefined),
                    };
                }
            }
            Utility::Required => {
                for field in &mut fields {
                    field.ty = match std::mem::replace(&mut field.ty, Type::Void) {
                        Type::Nullable(inner, Nothing::Undefined) => *inner,
                        Type::Nullable(inner, Nothing::Both) => {
                            Type::Nullable(inner, Nothing::Null)
                        }
                        other => other,
                    };
                }
            }
            Utility::Readonly => {
                for field in &mut fields {
                    field.readonly = true;
                }
            }
            Utility::Pick => {
                for key in &derived.keys {
                    if !fields.iter().any(|field| field.name == *key) {
                        let message = format!("`{shown}` has no property `{key}`");
                        return Err(self.error(derived.span, message));
                    }
                }
                fields.retain(|field| derived.keys.contains(&field.name));
            }
            Utility::Omit => fields.retain(|field| !derived.keys.contains(&field.name)),
            Utility::Intersect => {}
        }
        Ok(fields)
    }
}

/// Where the walk of a file notes an intersection: apart from the key of a type
/// that starts at the same place, such as the first of its types.
pub(crate) fn intersection_key(node: &js::TSIntersectionType) -> u32 {
    u32::MAX - node.span.start
}
