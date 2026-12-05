//! `this`, properties, methods and `new`.

use crate::dom::{Part, part_of};
use crate::objects::field_local;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

impl Checker {
    pub(crate) fn this(&mut self, pos: Pos) -> Option<typed::Expr> {
        if self.building() {
            return self.fail(pos, "`this` cannot be used until every field has a value");
        }
        let class = self.class.clone().expect("the frontend allows `this` here");
        Some(typed::Expr {
            ty: Type::Object(class),
            kind: typed::ExprKind::This,
        })
    }

    /// `object.property`
    pub(crate) fn member(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        property: &str,
    ) -> Option<typed::Expr> {
        // Before `this` exists, `this.field` reads the stand-in local.
        if matches!(object.kind, ExprKind::This) && self.building() {
            let class = self.class.clone().expect("in a constructor");
            if self.accessor(&class, property).is_some() {
                // Its getter would see an object that is not there yet.
                return self.this(pos);
            }
            let field = self.find_field(pos, &class, property)?;
            if self.is_unset(property) {
                return self.fail(
                    pos,
                    format!("field `{property}` is read before it has a value"),
                );
            }
            return Some(typed::Expr {
                ty: field.ty,
                kind: typed::ExprKind::Variable(field_local(property)),
            });
        }
        if let Some((owner, Part::Style)) = part_of(object) {
            let owner = self.value(owner, None)?;
            if matches!(owner.ty, Type::Element | Type::Input) {
                return self.style_property(pos, owner, property);
            }
        }
        let object_ast = object;
        let object = self.value(object, None)?;
        match &object.ty {
            Type::Nullable(..) => self.may_be_null(object_ast, &object.ty),
            Type::Object(owner)
                if self.tag_of(owner).is_some() && self.types[owner].tag_field == property =>
            {
                let boolean = self.types[owner].tag_boolean;
                Some(self.tag_value(object, boolean))
            }
            Type::Tagged(members) if self.union_field(members) == property => {
                let boolean = self.union_flag(members);
                Some(self.tag_value(object, boolean))
            }
            Type::Tagged(members) => {
                let members = members.clone();
                self.shared_field(pos, object_ast, object, &members, property)
            }
            Type::Error if property == "name" || property == "message" => Some(typed::Expr {
                ty: Type::String,
                kind: typed::ExprKind::ErrorPart {
                    error: Box::new(object),
                    name: property == "name",
                },
            }),
            Type::Element | Type::Input => self.element_property(pos, object, property),
            Type::KeyboardEvent => self.event_property(pos, object, property),
            Type::Rect => self.rect_property(pos, object, property),
            Type::SubmitEvent => {
                let message = format!("property `{property}` is not supported on `SubmitEvent`");
                let help = "`preventDefault()` is the one thing it offers";
                self.fail_with_help(pos, message, help)
            }
            Type::Record(value, kind) => {
                let (value, kind) = ((**value).clone(), kind.clone());
                let key = self.record_name(pos, &object.ty, property)?;
                Some(self.record_get(object, key, &value, &kind))
            }
            Type::RegExp => self.regexp_property(pos, object, property),
            Type::Map(..) | Type::Set(_) if property == "size" => {
                Some(self.collection_size(object))
            }
            Type::String | Type::Array(..) if property == "length" => Some(typed::Expr {
                ty: Type::I32,
                kind: typed::ExprKind::Length(Box::new(object)),
            }),
            Type::Object(owner) if self.accessor(owner, property).is_some() => {
                let owner = owner.clone();
                self.get_property(pos, object, &owner, property)
            }
            Type::Object(owner) => {
                let field = self.find_field(pos, &owner.clone(), property)?;
                Some(typed::Expr {
                    ty: field.ty,
                    kind: typed::ExprKind::Field {
                        object: Box::new(object),
                        field: property.to_string(),
                    },
                })
            }
            Type::Union(_) => {
                let found = type_name(&object.ty);
                let message = format!("property `{property}` does not exist on `{found}`");
                let needed = (property == "length").then_some(&Type::String);
                self.needs_narrowing(pos, object_ast, message, needed)
            }
            other => {
                let found = type_name(other);
                self.fail(
                    pos,
                    format!("property `{property}` does not exist on `{found}`"),
                )
            }
        }
    }

    pub(crate) fn new_object(
        &mut self,
        pos: Pos,
        class: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let signature = self.types[class].constructor.clone();
        let args = self.arguments(pos, class, &signature, args)?;
        Some(typed::Expr {
            ty: Type::Object(class.to_string()),
            kind: typed::ExprKind::New {
                class: class.to_string(),
                args,
            },
        })
    }

    /// A call to a method that a class declares.
    pub(crate) fn own_method_call(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        owner: &str,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if self.types[owner].generic_methods.contains_key(method) {
            return self.generic_method_call(pos, object, owner, method, args);
        }
        let info = &self.types[owner];
        let Some(found) = info.methods.get(method).cloned() else {
            if info.accessors.contains_key(method) {
                // A getter may give a function.
                let value = self.get_property(pos, object, owner, method)?;
                return self.apply_value(pos, method, value, args);
            }
            if info.fields.iter().any(|field| field.name == method) {
                // A field that holds a function can be called like a method.
                let field = self.find_field(pos, owner, method)?;
                let value = typed::Expr {
                    ty: field.ty,
                    kind: typed::ExprKind::Field {
                        object: Box::new(object),
                        field: method.to_string(),
                    },
                };
                return self.apply_value(pos, method, value, args);
            }
            return self.fail(
                pos,
                format!("method `{method}` does not exist on `{owner}`"),
            );
        };
        if found.private && self.class.as_deref() != Some(owner) {
            return self.fail(pos, format!("`{method}` is private to `{owner}`"));
        }
        let args = self.arguments(pos, method, &found.signature, args)?;
        Some(typed::Expr {
            ty: found.signature.return_type,
            kind: typed::ExprKind::MethodCall {
                object: Box::new(object),
                method: method.to_string(),
                args,
            },
        })
    }
}
