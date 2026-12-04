//! Unions of objects, told apart by `kind`.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Pos, Type};

pub(crate) fn kind_of(object: typed::Expr) -> typed::Expr {
    typed::Expr {
        ty: Type::String,
        kind: typed::ExprKind::Kind(Box::new(object)),
    }
}

impl Checker {
    /// The `kind` of an object type, if it declares one.
    pub(crate) fn tag_of(&self, name: &str) -> Option<&str> {
        self.types[name].tag.as_deref()
    }

    /// The property that tells the members of a union apart (`kind`, `type`, ...):
    /// that of the first.
    pub(crate) fn union_field(&self, members: &[String]) -> &str {
        members
            .first()
            .map_or("kind", |first| self.types[first].tag_field.as_str())
    }

    /// Is the tag of this union a boolean?
    pub(crate) fn union_flag(&self, members: &[String]) -> bool {
        members
            .first()
            .is_some_and(|first| self.types[first].tag_boolean)
    }

    /// The tag of an object, read: its text, or whether it is `true`.
    pub(crate) fn tag_value(&self, object: typed::Expr, boolean: bool) -> typed::Expr {
        let text = kind_of(object);
        if !boolean {
            return text;
        }
        typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::Binary {
                op: tsrs_frontend::ast::BinaryOp::Equal,
                left: Box::new(text),
                right: Box::new(typed::Expr {
                    ty: Type::String,
                    kind: typed::ExprKind::String("true".encode_utf16().collect()),
                }),
            },
        }
    }

    /// Which of these types has this `kind`.
    pub(crate) fn member_with_tag(&self, members: &[String], tag: &str) -> Option<String> {
        members
            .iter()
            .find(|member| self.tag_of(member) == Some(tag))
            .cloned()
    }

    /// The only member that has the property `name` always: what `"name" in x`
    /// tells. `Err(true)` if one has it only as an optional property, `Err(false)`
    /// if none has it or several do.
    pub(crate) fn member_with_field(
        &self,
        members: &[String],
        name: &str,
    ) -> Result<String, (bool, bool)> {
        let mut owners = Vec::new();
        let mut optional = false;
        for member in members {
            if let Some(field) = self.types[member].fields.iter().find(|f| f.name == name) {
                if matches!(
                    field.ty,
                    Type::Nullable(
                        _,
                        tsrs_frontend::ast::Nothing::Undefined | tsrs_frontend::ast::Nothing::Both
                    )
                ) {
                    optional = true;
                } else {
                    owners.push(member.clone());
                }
            }
        }
        match owners.as_slice() {
            [only] => Ok(only.clone()),
            [] => Err((optional, false)),
            _ => Err((false, true)),
        }
    }

    /// A property read from a union of objects, which every member must have,
    /// with the same type.
    pub(crate) fn shared_field(
        &mut self,
        pos: Pos,
        object_ast: &ast::Expr,
        object: typed::Expr,
        members: &[String],
        property: &str,
    ) -> Option<typed::Expr> {
        let found: Vec<Option<Type>> = members
            .iter()
            .map(|member| {
                let fields = &self.types[member].fields;
                let field = fields.iter().find(|field| field.name == property);
                field.map(|field| field.ty.clone())
            })
            .collect();
        if let Some(Some(first)) = found.first()
            && found.iter().all(|ty| ty.as_ref() == Some(first))
        {
            return Some(typed::Expr {
                ty: first.clone(),
                kind: typed::ExprKind::SharedField {
                    object: Box::new(object),
                    field: property.to_string(),
                },
            });
        }
        let union = type_name(&object.ty);
        let message = if found.iter().all(Option::is_some) {
            format!("property `{property}` has a different type in each of `{union}`")
        } else {
            format!("property `{property}` does not exist on `{union}`")
        };
        // Say which member has it, if one does.
        let owner = members.iter().zip(&found).find(|(_, ty)| ty.is_some());
        match owner {
            Some((owner, _)) => {
                self.needs_narrowing(pos, object_ast, message, Some(&Type::Object(owner.clone())))
            }
            None => self.fail(pos, message),
        }
    }
}
