//! Object literals with `...`.

use crate::state::Checker;
use crate::typed;
use crate::typed::ObjectPart;
use tsrs_frontend::ast::{self, ExprKind, Pos, Property, Type};

impl Checker {
    /// `{ ...other, name: value }`, where `other` has the type being made. So
    /// every property gets a value.
    pub(crate) fn spread_literal(
        &mut self,
        pos: Pos,
        name: &str,
        properties: &[Property],
    ) -> Option<typed::Expr> {
        let target = Type::Object(name.to_string());
        let fields = self.types[name].fields.clone();
        let tag = self.types[name].tag.clone();
        let tag_field = self.types[name].tag_field.clone();
        let tag_boolean = self.types[name].tag_boolean;
        let mut parts = Vec::new();
        let mut written: Vec<&str> = Vec::new();
        let mut failed = false;
        // Every property is checked before giving up on any of them.
        for property in properties {
            let part = match &property.value.kind {
                ExprKind::Spread(source) => {
                    // As TS does: what stands before would be lost. An optional
                    // property may be missing from the source, and then stays.
                    let lost = written.iter().find(|name| {
                        let field = fields.iter().find(|field| field.name == **name);
                        field.is_some_and(|field| !field.ty.is_undefinable())
                    });
                    if let Some(lost) = lost {
                        let message =
                            format!("`{lost}` is overwritten by the `...` that follows it");
                        self.fail(property.pos, message)
                    } else {
                        self.spread_source(source, &target).map(ObjectPart::Spread)
                    }
                }
                _ if property.name == tag_field && tag.is_some() => {
                    if super::literal::tag_literal(&property.value, tag_boolean) == tag {
                        continue;
                    }
                    let expected = tag.clone().unwrap_or_default();
                    let message =
                        format!("the `{tag_field}` of a `{name}` is always \"{expected}\"");
                    self.fail(property.value.pos, message)
                }
                _ => {
                    let Some(field) = fields.iter().find(|field| field.name == property.name)
                    else {
                        let message = format!("`{name}` has no property `{}`", property.name);
                        self.fail::<()>(property.pos, message);
                        failed = true;
                        continue;
                    };
                    if written.contains(&property.name.as_str()) {
                        let message = format!("property `{}` is given twice", property.name);
                        self.fail(property.pos, message)
                    } else {
                        written.push(&property.name);
                        let value = self.expect(&property.value, &field.ty);
                        value.map(|value| ObjectPart::Field(property.name.clone(), value))
                    }
                }
            };
            match part {
                Some(part) => parts.push(part),
                None => failed = true,
            }
        }
        if failed {
            return None;
        }
        // Without a source, which failed above, something would have no value.
        if !parts
            .iter()
            .any(|part| matches!(part, ObjectPart::Spread(_)))
        {
            return self.fail(pos, "this object is missing properties");
        }
        Some(typed::Expr {
            ty: target,
            kind: typed::ExprKind::SpreadObject {
                name: name.to_string(),
                parts,
                fields: fields
                    .iter()
                    .map(|field| (field.name.clone(), field.ty.clone()))
                    .collect(),
            },
        })
    }

    fn spread_source(&mut self, source: &ast::Expr, target: &Type) -> Option<typed::Expr> {
        let checked = self.value(source, Some(target))?;
        self.convert(source, checked, target)
    }
}
