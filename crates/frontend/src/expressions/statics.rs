//! `Class.member`, for the `static` members of a class.

use crate::ast::{AssignOp, Expr, ExprKind, StmtKind, TypeKind};
use crate::lower::{Lowered, Lowerer, Static};
use oxc_ast::ast::{self as js, Expression};

impl Lowerer {
    /// The member that `node` names, if what is before its dot is a class.
    pub(crate) fn static_member(
        &self,
        node: &js::StaticMemberExpression,
    ) -> Lowered<Option<Static>> {
        let Expression::Identifier(id) = &node.object else {
            return Ok(None);
        };
        let written = id.name.as_str();
        let Some((class, TypeKind::Class)) = self.named_object(written) else {
            return Ok(None);
        };
        if self.find(written).is_some() {
            return Ok(None);
        }
        let member = node.property.name.as_str();
        if self.file().type_only.contains(written) {
            let message = format!(
                "`{written}` was imported with `import type`, so it can only be used as a type"
            );
            return Err(self
                .error(id.span, message)
                .with_help("remove `type` from its import"));
        }
        let key = (class.to_string(), member.to_string());
        let Some(found) = self.statics.get(&key) else {
            let message = format!("`{written}` has no static member `{member}`");
            return Err(self.error(node.span, message));
        };
        if found.private && self.current_class.as_deref() != Some(class) {
            let message = format!("`{member}` is private to `{written}`");
            return Err(self.error(node.span, message));
        }
        // As in JS, a class does not exist before its line.
        let (file, start) = found.declared;
        if self.in_initializer && file == self.current && node.span.start < start {
            let message = format!("`{written}` is used before its declaration");
            return Err(self.error(node.span, message));
        }
        Ok(Some(found.clone()))
    }

    /// `Class.member` as written.
    fn shown(&self, node: &js::StaticMemberExpression, member: &str) -> String {
        let class = match &node.object {
            Expression::Identifier(id) => id.name.as_str(),
            _ => "",
        };
        format!("{class}.{member}")
    }

    /// The value of a static field, or a static method used as a value.
    pub(crate) fn static_value(
        &mut self,
        found: &Static,
        node: &js::StaticMemberExpression,
    ) -> Lowered<ExprKind> {
        let name = found.program_name.as_str();
        if let Some(getter) = &found.getter {
            return Ok(ExprKind::Call {
                callee: getter.clone(),
                args: Vec::new(),
            });
        }
        if found.setter.is_some() {
            let member = node.property.name.as_str();
            let message = format!(
                "`{}` has only a setter, so it cannot be read",
                self.shown(node, member)
            );
            return Err(self.error(node.span, message));
        }
        if !found.field {
            return Ok(ExprKind::FunctionValue(name.to_string()));
        }
        // A function that has read a `readonly` one before has a local copy.
        if self.find(name).is_some() {
            let binding = self.variable(name, node.span)?;
            return Ok(ExprKind::Variable {
                id: binding.id,
                name: name.to_string(),
            });
        }
        let global = self.globals[name];
        self.global_value(name, name.to_string(), global, node.span)
    }

    /// `Class.method(...)`, or a call of the function a static field holds.
    pub(crate) fn static_call(
        &mut self,
        found: &Static,
        node: &js::CallExpression,
        callee: &js::StaticMemberExpression,
    ) -> Lowered<ExprKind> {
        let accessor = found.getter.is_some() || found.setter.is_some();
        if !found.field && !accessor {
            return Ok(ExprKind::Call {
                callee: found.program_name.clone(),
                args: self.spreadable(&node.arguments)?,
            });
        }
        let pos = self.position(callee.span);
        let kind = self.static_value(found, callee)?;
        Ok(ExprKind::Apply {
            callee: Box::new(Expr { pos, kind }),
            args: self.arguments(&node.arguments)?,
        })
    }

    /// `Class.field = value`, and `+=` and the like.
    pub(crate) fn static_assignment(
        &mut self,
        found: &Static,
        node: &js::StaticMemberExpression,
        op: AssignOp,
        value: Expr,
    ) -> Lowered<StmtKind> {
        let name = found.program_name.clone();
        if found.getter.is_some() || found.setter.is_some() {
            let shown = self.shown(node, node.property.name.as_str());
            let Some(setter) = &found.setter else {
                let message = format!("`{shown}` has only a getter, so it cannot be assigned");
                return Err(self.error(node.span, message));
            };
            if op != AssignOp::Set {
                let symbol = match op {
                    AssignOp::Add => "+",
                    AssignOp::Subtract => "-",
                    AssignOp::Multiply => "*",
                    AssignOp::Divide => "/",
                    _ => "%",
                };
                let message = format!(
                    "`{symbol}=` on a static getter and setter is not supported yet: \
                     write `{shown} = {shown} {symbol} ...`"
                );
                return Err(self.error(node.span, message));
            }
            let pos = self.position(node.span);
            return Ok(StmtKind::Call(Expr {
                pos,
                kind: ExprKind::Call {
                    callee: setter.clone(),
                    args: vec![value],
                },
            }));
        }
        if !found.field {
            let message = format!("cannot assign to `{name}`: it is a method");
            return Err(self.error(node.span, message));
        }
        if found.readonly {
            return Err(self.error(node.span, format!("`{name}` is readonly")));
        }
        self.require_ready(&name, self.globals[&name], node.span)?;
        Ok(StmtKind::AssignGlobal { name, op, value })
    }

    /// An assignment to `object.property`: to a static field, or to a field of
    /// an object.
    pub(crate) fn member_assignment(
        &mut self,
        node: &js::StaticMemberExpression,
        op: AssignOp,
        value: impl FnOnce(&mut Lowerer) -> Lowered<Expr>,
    ) -> Lowered<StmtKind> {
        if self.enum_object(&node.object).is_some() {
            return Err(self.error(node.span, "a member of an enum cannot be assigned"));
        }
        if let Some(found) = self.static_member(node)? {
            let value = value(self)?;
            return self.static_assignment(&found, node, op, value);
        }
        // Lowered in the order JS evaluates them.
        Ok(StmtKind::AssignField {
            object: self.expression(&node.object)?,
            field: node.property.name.to_string(),
            op,
            value: value(self)?,
        })
    }
}
