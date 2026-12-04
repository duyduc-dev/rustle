//! Assignment to fields.

use crate::dom::{Part, part_of};
use crate::objects::field_local;
use crate::state::Checker;
use crate::state::Place;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Access, AssignOp, ExprKind, Pos, Type};

impl Checker {
    pub(crate) fn field_assignment(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        field: &str,
        op: AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let place = Place::Field(field.to_string());
        let on_this = matches!(object.kind, ExprKind::This);
        if on_this && self.building() {
            let class = self.class.clone().expect("in a constructor");
            if self.accessor(&class, field).is_some() {
                self.this(pos)?;
            }
            let info = self.find_field(pos, &class, field)?;
            if self.is_unset(field) {
                if op != AssignOp::Set {
                    return self.fail(
                        pos,
                        format!("field `{field}` is read before it has a value"),
                    );
                }
                // Reported once: do not also complain that it is never set.
                if let Some(construction) = &mut self.constructor {
                    construction.unset.remove(field);
                }
                return self.fail_with_help(
                    pos,
                    format!(
                        "field `{field}` must get its first value directly in the constructor, \
                         not inside a block, `if` or loop"
                    ),
                    "give it a value first, then change it",
                );
            }
            let name = field_local(field);
            if let Some(construction) = &mut self.constructor {
                construction.changed.insert(name.clone());
            }
            let value = self.assigned_value(pos, &info.ty, &place, op, value)?;
            return Some(typed::StmtKind::Assign {
                name,
                shared: false,
                op,
                value,
            });
        }

        if let Some((owner, Part::Style)) = part_of(object) {
            let owner = self.value(owner, None)?;
            if matches!(owner.ty, Type::Element | Type::Input) {
                return self.style_assignment(pos, owner, field, op, value);
            }
        }
        let object_ast = object;
        let Some(object) = self.value(object, None) else {
            // Still look for mistakes in the value.
            self.value(value, None);
            return None;
        };
        if matches!(object.ty, Type::Nullable(..)) {
            return self.may_be_null(object_ast, &object.ty);
        }
        let tagged = match &object.ty {
            Type::Object(owner) => {
                self.tag_of(owner).is_some() && self.types[owner].tag_field == field
            }
            Type::Tagged(members) => self.union_field(members) == field,
            _ => false,
        };
        if tagged {
            return self.fail(pos, format!("`{field}` cannot be changed"));
        }
        if matches!(object.ty, Type::Element | Type::Input) {
            return self.element_assignment_to(pos, object, field, op, value);
        }
        if let Type::Record(held, kind) = &object.ty {
            // `record.name = v` is `record["name"] = v`.
            let (held, kind) = ((**held).clone(), kind.clone());
            let key = self.record_name(pos, &object.ty, field);
            let target = (object_ast, None, key);
            return self.record_assignment(pos, object, target, op, value, (&held, &kind));
        }
        if matches!(object.ty, Type::Tagged(_)) {
            let union = type_name(&object.ty);
            let message = format!("`{field}` of a `{union}` cannot be assigned");
            return self.needs_narrowing(pos, object_ast, message, None);
        }
        // `list.length = n` cuts a list short.
        if let (Type::Array(_, access), "length") = (&object.ty, field) {
            return self.set_length(pos, object.clone(), *access, op, value);
        }
        let Type::Object(owner) = object.ty.clone() else {
            let found = type_name(&object.ty);
            let message = if field == "length" {
                format!("`length` of a `{found}` cannot be assigned")
            } else if object.ty == Type::RegExp && field == "lastIndex" {
                return self.set_last_index(pos, object.clone(), op, value);
            } else if object.ty == Type::RegExp {
                format!("`{field}` of a `RegExp` cannot be assigned: it can only be read")
            } else {
                format!("property `{field}` does not exist on `{found}`")
            };
            return self.fail(pos, message);
        };
        if self.accessor(&owner, field).is_some() {
            let target = (object_ast, object);
            return self.set_property(pos, target, &owner, field, (op, value));
        }
        let info = self.find_field(pos, &owner, field)?;
        if self.is_trait(&owner) && matches!(info.ty, Type::Function { .. }) {
            let message = format!("method `{field}` of `{owner}` cannot be assigned");
            return self.fail(pos, message);
        }
        // A constructor may still set its own `readonly` fields.
        if info.readonly && !(on_this && self.constructor.is_some()) {
            return self.fail(pos, format!("`{field}` is readonly"));
        }
        let value = self.assigned_value(pos, &info.ty, &place, op, value)?;
        Some(typed::StmtKind::AssignField {
            object,
            field: field.to_string(),
            op,
            value,
        })
    }
}

impl Checker {
    /// `list.length = n`. Making a list longer would leave holes, which tsrs has no
    /// value for, so that stops the program where JavaScript carries on.
    fn set_length(
        &mut self,
        pos: Pos,
        list: typed::Expr,
        access: Access,
        op: ast::AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        if access != Access::Full {
            return self.fail(pos, "the length of a `readonly` array cannot be changed");
        }
        if op != ast::AssignOp::Set {
            let message = "only `list.length = n` is supported, not `+=` and the like";
            return self.fail(pos, message);
        }
        let length = self.any_number(value)?;
        let call = typed::Expr {
            ty: Type::Void,
            kind: typed::ExprKind::ListCall {
                object: Box::new(list),
                method: typed::ListMethod::SetLength,
                args: vec![length],
            },
        };
        Some(typed::StmtKind::Call(call))
    }
}

impl Checker {
    /// `regexp.lastIndex = n`: where the next `test` or `exec` of a `g` or `y`
    /// expression starts.
    fn set_last_index(
        &mut self,
        pos: Pos,
        regexp: typed::Expr,
        op: ast::AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        if op != ast::AssignOp::Set {
            let message = "only `regexp.lastIndex = n` is supported, not `+=` and the like";
            return self.fail(pos, message);
        }
        let value = self.expect(value, &Type::Number)?;
        let call = typed::Expr {
            ty: Type::Void,
            kind: typed::ExprKind::RegExpSetLastIndex {
                regexp: Box::new(regexp),
                value: Box::new(value),
            },
        };
        Some(typed::StmtKind::Call(call))
    }
}
