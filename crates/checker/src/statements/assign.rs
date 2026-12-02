//! Assignment to variables and array elements.

use crate::expressions;
use crate::narrow;
use crate::state::Checker;
use crate::state::Place;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Access, BindingId, Pos, Type};

impl Checker {
    pub(crate) fn variable_assignment(
        &mut self,
        pos: Pos,
        id: BindingId,
        name: &str,
        op: ast::AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        if self.failed.contains(&id) {
            return None;
        }
        let target = self.variables[&id].clone();
        let place = Place::Variable(name.to_string());
        if !narrow::can_narrow(&target) {
            let value = self.assigned_value(pos, &target, &place, op, value)?;
            // A `string` may have been shown to be one of some texts.
            self.narrowed.remove(&id);
            return Some(typed::StmtKind::Assign {
                name: name.to_string(),
                shared: self.shared.contains(&id),
                op,
                value,
            });
        }
        if op == ast::AssignOp::Set {
            let checked = self.expect(value, &target);
            self.note_assigned(id, value, checked.as_ref());
            return Some(typed::StmtKind::Assign {
                name: name.to_string(),
                shared: self.shared.contains(&id),
                op,
                value: checked?,
            });
        }
        // `x += v` works on what `x` is known to hold, and is `x = x + v`.
        let current = self.read(id, name);
        let held = current.ty.clone();
        let by_closure = self.assigned_by_closures.contains(&id);
        if matches!(held, Type::Nullable(..)) {
            let help = if by_closure {
                format!("an arrow function assigns `{name}`, so a check cannot narrow it")
            } else {
                format!("check it first: `if ({name} !== null) {{ ... }}`")
            };
            return self.fail_with_help(pos, format!("`{name}` may be `null`"), help);
        }
        if matches!(held, Type::Union(_) | Type::Tagged(_)) {
            let message = format!("`{name}` is a `{}` here", type_name(&held));
            let help = if by_closure {
                format!("an arrow function assigns `{name}`, so a check cannot narrow it")
            } else if matches!(held, Type::Union(_)) {
                "check what it holds first, with `typeof`".to_string()
            } else {
                "check which it is first, with its `kind`".to_string()
            };
            return self.fail_with_help(pos, message, help);
        }
        let added = self.assigned_value(pos, &held, &place, op, value)?;
        Some(typed::StmtKind::Assign {
            name: name.to_string(),
            shared: self.shared.contains(&id),
            op: ast::AssignOp::Set,
            value: expressions::updated(current, &target, op, added),
        })
    }

    /// The right-hand side of `=`, `+=`, `++` and friends, stored in a place of
    /// type `target`.
    pub(crate) fn assigned_value(
        &mut self,
        pos: Pos,
        target: &Type,
        place: &Place,
        op: ast::AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::Expr> {
        if op == ast::AssignOp::Set {
            return self.expect(value, target);
        }
        let kind = type_name(target);
        // How error messages refer to the thing assigned to.
        let subject = match place {
            Place::Variable(name) => format!("`{name}` is a `{kind}`, so it"),
            Place::Element => format!("a `{kind}` element"),
            Place::Field(name) => format!("field `{name}` is a `{kind}`, so it"),
        };
        match target {
            Type::String if op == ast::AssignOp::Add => {
                // As with `+`, numbers and booleans are turned into text.
                self.text(value)
            }
            Type::String => self.fail(
                pos,
                format!("{subject} can only be assigned with `=` or `+=`"),
            ),
            Type::I32 if op == ast::AssignOp::Divide => {
                let (stored_in, help) = match place {
                    Place::Variable(name) => (
                        format!("the `i32` variable `{name}`"),
                        format!("write `{name} = toI32({name} / ...)`"),
                    ),
                    Place::Element => (
                        "an `i32` element".to_string(),
                        "assign `toI32(...)` of the division with `=`".to_string(),
                    ),
                    Place::Field(name) => (
                        format!("the `i32` field `{name}`"),
                        "assign `toI32(...)` of the division with `=`".to_string(),
                    ),
                };
                self.fail_with_help(
                    pos,
                    format!("`/=` produces a `number`, which cannot be stored in {stored_in}"),
                    help,
                )
            }
            Type::Number | Type::I32 => self.expect(value, target),
            _ => self.fail(pos, format!("{subject} can only be assigned with `=`")),
        }
    }

    pub(crate) fn element_assignment(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        index: &ast::Expr,
        op: ast::AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let object_ast = object;
        let object = self.value(object, None);
        if let Some(record) = &object
            && let Type::Record(held, kind) = &record.ty
        {
            let (held, kind) = ((**held).clone(), kind.clone());
            let key = self.record_key(index, &kind);
            let target = (object_ast, Some(index), key);
            return self.record_assignment(pos, object?, target, op, value, (&held, &kind));
        }
        if let Some(tuple) = &object
            && matches!(tuple.ty, Type::Tuple(_))
        {
            return self.tuple_assignment(pos, object?, index, op, value, object_ast);
        }
        let index = self.index_value(index);
        if let Some(checked) = &object
            && matches!(checked.ty, Type::Nullable(..))
        {
            return self.may_be_null(object_ast, &checked.ty);
        }
        let element = match object.as_ref().map(|object| &object.ty) {
            Some(Type::Array(element, Access::Full)) => (**element).clone(),
            Some(found @ Type::Array(_, Access::ReadOnly)) => {
                let found = found.clone();
                return self.cannot_assign_item(pos, &found);
            }
            Some(Type::String) => return self.fail(pos, "strings cannot be changed"),
            Some(other) => {
                let found = type_name(other);
                return self.fail(pos, format!("`{found}` cannot be indexed"));
            }
            None => return None,
        };
        let value = self.assigned_value(pos, &element, &Place::Element, op, value);
        Some(typed::StmtKind::AssignElement {
            object: object?,
            index: index?,
            op,
            value: value?,
        })
    }

    /// `tuple[0] = value`, and `tuple[0] += value`, which is `tuple[0] = tuple[0] + value`
    /// and so needs a tuple that can be read twice.
    fn tuple_assignment(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        index: &ast::Expr,
        op: ast::AssignOp,
        value: &ast::Expr,
        object_ast: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let at = self.tuple_position(&object.ty, index)?;
        let Type::Tuple(items) = &object.ty else {
            return None;
        };
        let target = items[at].clone();
        let added = self.assigned_value(pos, &target, &Place::Element, op, value)?;
        let value = if op == ast::AssignOp::Set {
            added
        } else {
            if narrow::may_run_code(object_ast) {
                let message = "a tuple that is worked out by a call cannot be changed with `+=`";
                return self.fail_with_help(pos, message, "write `p[0] = p[0] + ...`");
            }
            let current = self.tuple_item(object.clone(), index)?;
            expressions::updated(current, &target, op, added)
        };
        Some(typed::StmtKind::AssignTupleItem { object, at, value })
    }
}
