//! Union types.

use crate::ast::Nothing;
use crate::ast::Type;
use crate::ast::TypeKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, TSType};
use oxc_span::Span;
use std::collections::HashMap;

fn nullable_if(nothing: Option<Nothing>, ty: Type) -> Type {
    match nothing {
        Some(nothing) => Type::Nullable(Box::new(ty), nothing),
        None => ty,
    }
}

impl Lowerer {
    /// `A | B`, `T | null` or `T | undefined`, or a union with either.
    pub(crate) fn union_type(&self, union: &js::TSUnionType) -> Lowered<Type> {
        let mut members = Vec::new();
        let mut found: Vec<Nothing> = Vec::new();
        for ty in &union.types {
            let lowered = match ty {
                TSType::TSNullKeyword(_) => {
                    found.push(Nothing::Null);
                    continue;
                }
                TSType::TSUndefinedKeyword(_) => {
                    found.push(Nothing::Undefined);
                    continue;
                }
                other => self.value_type(other)?,
            };
            // A union in parentheses, or named with `type`, joins this one.
            let lowered = match lowered {
                Type::Nullable(inner, nothing) => {
                    found.push(nothing);
                    *inner
                }
                other => other,
            };
            match lowered {
                Type::Union(inner) => members.extend(inner),
                Type::Tagged(names) => members.extend(names.into_iter().map(Type::Object)),
                other => members.push(other),
            }
        }
        found.dedup();
        let nothing = match found.as_slice() {
            [] => None,
            [first, rest @ ..] if rest.iter().all(|other| other == first) => Some(*first),
            _ => Some(Nothing::Both),
        };
        if members.iter().any(|member| matches!(member, Type::Text(_))) {
            let ty = self.text_union(union.span, members)?;
            return Ok(nullable_if(nothing, ty));
        }
        // The same order however it was written, so that equal unions are equal.
        let order = |ty: &Type| match ty {
            Type::Number => (0, String::new()),
            Type::I32 => (1, String::new()),
            Type::String => (2, String::new()),
            Type::Boolean => (3, String::new()),
            Type::Object(name) => (4, name.clone()),
            _ => (5, String::new()),
        };
        members.sort_by_key(order);
        members.dedup();
        let ty = match members.len() {
            0 => {
                let word = nothing.map_or("null", Nothing::word);
                return Err(self.error(union.span, format!("a type cannot be only `{word}`")));
            }
            1 => members.remove(0),
            _ if members.iter().all(|m| matches!(m, Type::Object(_))) => {
                self.tagged_union(union.span, members)?
            }
            _ => {
                let objects = members
                    .iter()
                    .all(|member| matches!(member, Type::Object(_) | Type::Applied(..)));
                if objects {
                    // Objects told apart by `kind`, some of them generic: it is checked
                    // as it would be with their own names, and stays a `Union` until
                    // their copies are known (`Generics::normalize`).
                    let bases = members
                        .iter()
                        .map(|member| match member {
                            Type::Applied(name, _) => Type::Object(name.clone()),
                            other => other.clone(),
                        })
                        .collect();
                    self.tagged_union(union.span, bases)?;
                    return Ok(nullable_if(nothing, Type::Union(members)));
                }
                if members
                    .iter()
                    .any(|member| matches!(member, Type::Applied(..)))
                {
                    let message = "a generic type cannot be a member of a union yet";
                    return Err(self
                        .error(union.span, message)
                        .with_help("`T | null` works"));
                }
                if members.iter().any(|member| order(member).0 >= 4) {
                    return Err(self
                        .error(
                            union.span,
                            "a union can combine either `number`, `i32`, `string` and `boolean`, \
                             or object types with a `kind`",
                        )
                        .with_help("`T | null` and `T | undefined` work with any type"));
                }
                if members.contains(&Type::Number) && members.contains(&Type::I32) {
                    return Err(self
                        .error(
                            union.span,
                            "`number` and `i32` cannot be in one union: `typeof` calls both \
                             \"number\"",
                        )
                        .with_help("use `number`"));
                }
                Type::Union(members)
            }
        };
        Ok(nullable_if(nothing, ty))
    }

    /// A union with literal texts in it: of these texts only, unless any
    /// `string` is allowed too.
    fn text_union(&self, span: Span, members: Vec<Type>) -> Lowered<Type> {
        let mut texts = Vec::new();
        let mut any = false;
        for member in members {
            match member {
                Type::Text(more) => texts.extend(more),
                Type::String => any = true,
                _ => {
                    return Err(self.error(
                        span,
                        "literal texts can only be joined with each other, `string` and `null`",
                    ));
                }
            }
        }
        texts.sort();
        texts.dedup();
        Ok(if any { Type::String } else { Type::Text(texts) })
    }

    /// A union of object types, which must each have a different `kind`.
    pub(crate) fn tagged_union(&self, span: Span, members: Vec<Type>) -> Lowered<Type> {
        let mut names = Vec::new();
        let mut taken: HashMap<&str, &str> = HashMap::new();
        // Objects with no `kind` at all are told apart by `"name" in value`.
        let untagged = members.iter().all(|member| match member {
            Type::Object(name) => !self.tags.contains_key(name),
            _ => false,
        });
        for member in &members {
            let Type::Object(name) = member else {
                unreachable!("the caller passes objects");
            };
            if self.types.get(name) == Some(&TypeKind::Class) {
                return Err(self.error(span, format!("class `{name}` cannot be in a union yet")));
            }
            if untagged {
                names.push(name.clone());
                continue;
            }
            let Some(tag) = self.tags.get(name) else {
                return Err(self
                    .error(
                        span,
                        format!("`{name}` cannot be in a union without a `kind`"),
                    )
                    .with_help("add a property such as `kind: \"circle\";` to each member"));
            };
            let field = self.tag_fields.get(name).map(String::as_str);
            let first = names.first().and_then(|first| self.tag_fields.get(first));
            if first.is_some_and(|first| Some(first.as_str()) != field) {
                let message = "the members of a union must tell themselves apart by the same \
                               property";
                return Err(self.error(span, message));
            }
            let first = names.first().map(|first| self.tag_booleans.contains(first));
            if first.is_some_and(|first| first != self.tag_booleans.contains(name)) {
                let message = "the members of a union cannot tell themselves apart by a text in \
                               one and a boolean in another";
                return Err(self.error(span, message));
            }
            if let Some(other) = taken.insert(tag, name) {
                return Err(self.error(
                    span,
                    format!("`{other}` and `{name}` have the same `kind`, \"{tag}\""),
                ));
            }
            names.push(name.clone());
        }
        Ok(Type::Tagged(names))
    }
}
