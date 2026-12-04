//! Object literals.

use crate::objects::FieldInfo;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, ExprKind, Pos, Property, Type, TypeKind};

/// The text of a string written in the source.
pub(crate) fn literal_text(expr: &ast::Expr) -> Option<String> {
    match &expr.kind {
        ExprKind::String(units) => String::from_utf16(units).ok(),
        // The tag of `ok: true`, which is the text "true" in the type.
        ExprKind::Boolean(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// The tag a literal gives: a text where the tag is a text, a boolean where it is
/// a boolean (`ok: "true"` is not `ok: true`).
pub(crate) fn tag_literal(expr: &ast::Expr, boolean: bool) -> Option<String> {
    match (&expr.kind, boolean) {
        (ExprKind::String(_), false) | (ExprKind::Boolean(_), true) => literal_text(expr),
        _ => None,
    }
}

impl Checker {
    pub(crate) fn object_literal(
        &mut self,
        pos: Pos,
        properties: &[Property],
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        if !matches!(expected, Some(Type::Record(..)))
            && let Some(property) = properties.iter().find(|p| p.computed.is_some())
        {
            let message = "a computed key `[key]` is only supported where a `Record` is wanted";
            return self.fail(property.pos, message);
        }
        let name = match expected {
            Some(Type::Record(value, kind)) => {
                return self.record_literal(pos, properties, value, kind);
            }
            Some(Type::Object(name)) => name.clone(),
            Some(Type::Tagged(members)) => self.literal_member(pos, properties, members)?,
            Some(other) => {
                let found = type_name(other);
                return self.fail(pos, format!("expected `{found}`, found an object"));
            }
            None => {
                return self.fail_with_help(
                    pos,
                    "cannot tell what type this object is",
                    "give it a type, such as `const point: Point = { ... }`",
                );
            }
        };
        if self.is_trait(&name) && properties.iter().any(|property| property.name == "...") {
            let message = "`...` cannot make an interface that is extended or implemented yet";
            return self.fail(pos, message);
        }
        if self.types[&name].kind == TypeKind::Class {
            return self.fail(
                pos,
                format!("`{name}` is a class: create it with `new {name}(...)`"),
            );
        }
        if properties.iter().any(|property| property.name == "...") {
            return self.spread_literal(pos, &name, properties);
        }
        let fields = self.types[&name].fields.clone();
        let tag = self.types[&name].tag.clone();
        let tag_field = self.types[&name].tag_field.clone();
        let tag_boolean = self.types[&name].tag_boolean;
        let mut given = HashSet::new();
        let mut tag_given = false;
        // Check every property before giving up on any of them.
        let mut checked = Vec::new();
        for property in properties {
            let property_name = &property.name;
            // The `kind` is part of the type, so it is not stored.
            if *property_name == tag_field
                && let Some(tag) = &tag
            {
                if tag_given {
                    self.fail::<()>(
                        property.pos,
                        format!("property `{tag_field}` is given twice"),
                    );
                    checked.push(None);
                } else if tag_literal(&property.value, tag_boolean).as_ref() != Some(tag) {
                    self.fail::<()>(
                        property.value.pos,
                        format!("the `{tag_field}` of a `{name}` is always \"{tag}\""),
                    );
                    checked.push(None);
                }
                tag_given = true;
                continue;
            }
            let Some(field) = fields.iter().find(|field| field.name == *property_name) else {
                self.fail::<()>(
                    property.pos,
                    format!("`{name}` has no property `{property_name}`"),
                );
                checked.push(None);
                continue;
            };
            if !given.insert(property_name.clone()) {
                self.fail::<()>(
                    property.pos,
                    format!("property `{property_name}` is given twice"),
                );
                checked.push(None);
                continue;
            }
            let value = self.expect(&property.value, &field.ty);
            checked.push(value.map(|value| (property_name.clone(), value)));
        }
        checked.extend(left_out(&fields, &given));
        let mut missing: Vec<String> = fields
            .iter()
            .filter(|field| !field.ty.is_undefinable() && !given.contains(&field.name))
            .map(|field| format!("`{}`", field.name))
            .collect();
        if tag.is_some() && !tag_given {
            missing.insert(0, "`kind`".to_string());
        }
        if !missing.is_empty() {
            return self.fail(
                pos,
                format!("this `{name}` is missing {}", missing.join(", ")),
            );
        }
        Some(typed::Expr {
            ty: Type::Object(name.clone()),
            kind: typed::ExprKind::ObjectLiteral {
                name,
                fields: checked.into_iter().collect::<Option<Vec<_>>>()?,
            },
        })
    }

    /// Which member of a union with no `kind` an object literal is: the one whose
    /// properties are the ones written (each required one given, none unknown).
    fn untagged_member(
        &mut self,
        pos: Pos,
        properties: &[Property],
        members: &[String],
        union: &str,
    ) -> Option<String> {
        let fits: Vec<&String> = members
            .iter()
            .filter(|member| {
                let fields = &self.types[*member].fields;
                properties
                    .iter()
                    .all(|property| fields.iter().any(|field| field.name == property.name))
                    && fields.iter().all(|field| {
                        field.ty.is_undefinable()
                            || properties
                                .iter()
                                .any(|property| property.name == field.name)
                    })
            })
            .collect();
        match fits.as_slice() {
            [only] => Some((*only).clone()),
            [] => self.fail_with_help(
                pos,
                format!("this object is none of `{union}`"),
                "write all the properties of one of them, and no others",
            ),
            _ => self.fail_with_help(
                pos,
                format!("this object could be more than one of `{union}`"),
                "give a property that only one of them has",
            ),
        }
    }

    /// Which member of a union an object literal is, going by its `kind`.
    pub(crate) fn literal_member(
        &mut self,
        pos: Pos,
        properties: &[Property],
        members: &[String],
    ) -> Option<String> {
        let union = members.join(" | ");
        if members.iter().all(|member| self.tag_of(member).is_none()) {
            return self.untagged_member(pos, properties, members, &union);
        }
        let field = self.union_field(members).to_string();
        let kind = properties.iter().find(|property| property.name == field);
        let Some(kind) = kind else {
            let example = self
                .tag_of(&members[0])
                .expect("members have one")
                .to_string();
            return self.fail_with_help(
                pos,
                format!("this object needs a `{field}` to say which of `{union}` it is"),
                format!("add one, such as `{field}: \"{example}\"`"),
            );
        };
        let boolean = self.union_flag(members);
        let found =
            tag_literal(&kind.value, boolean).and_then(|text| self.member_with_tag(members, &text));
        match found {
            Some(member) => Some(member),
            None => {
                let tags: Vec<String> = members
                    .iter()
                    .filter_map(|member| self.tag_of(member))
                    .map(|tag| {
                        if boolean {
                            tag.to_string()
                        } else {
                            format!("\"{tag}\"")
                        }
                    })
                    .collect();
                self.fail(
                    kind.value.pos,
                    format!(
                        "the `{field}` here must be written as {}",
                        tags.join(" or ")
                    ),
                )
            }
        }
    }
}

/// The optional properties that a literal does not give: they are not there.
fn left_out(fields: &[FieldInfo], given: &HashSet<String>) -> Vec<Option<(String, typed::Expr)>> {
    let absent = fields
        .iter()
        .filter(|field| field.ty.is_undefinable() && !given.contains(&field.name));
    absent
        .map(|field| {
            let value = typed::Expr {
                ty: field.ty.clone(),
                kind: typed::ExprKind::Absent,
            };
            Some((field.name.clone(), value))
        })
        .collect()
}
