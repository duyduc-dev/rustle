//! Checks one expression.

use crate::expressions::Branches;
use crate::expressions::Chain;
use crate::expressions::number_literal;
use crate::expressions::string_literal;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Type};

impl Checker {
    /// An expression used for its value. `expected` is a hint that decides the
    /// type of literals; the result may still have another type.
    pub(crate) fn value(
        &mut self,
        expr: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let wanted = expected;
        // A literal that could also be `null` takes the other type.
        let expected = match expected {
            Some(Type::Nullable(inner)) => Some(&**inner),
            other => other,
        };
        // In a union, a literal is an `i32` only if the union has that.
        let expected = match expected {
            Some(Type::Union(members)) => members.contains(&Type::I32).then_some(&Type::I32),
            other => other,
        };
        match &expr.kind {
            ExprKind::Null => self.fail(
                expr.pos,
                "`null` can only be used where a `T | null` is expected",
            ),
            ExprKind::Coalesce { left, right } => self.coalesce(left, right, wanted),
            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            } => {
                let branches = Branches {
                    condition,
                    then_value,
                    else_value,
                };
                self.conditional(expr.pos, branches, expected)
            }
            ExprKind::Math { func, args } => self.math(expr.pos, *func, args, expected),
            ExprKind::NumberOp { func, args } => self.number_call(expr.pos, *func, args),
            ExprKind::Console { method, .. } => {
                let name = method.name();
                self.fail(
                    expr.pos,
                    format!("`console.{name}` does not return a value"),
                )
            }
            ExprKind::TypeofIs {
                value,
                tag,
                negated,
            } => self.typeof_is(expr.pos, value, *tag, *negated),
            ExprKind::Arrow(arrow) => self.arrow(arrow),
            ExprKind::FunctionValue(name) => self.function_value(name),
            ExprKind::Apply { callee, args } => {
                let call = self.apply(expr.pos, callee, args)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, "this function does not return a value");
                }
                Some(call)
            }
            ExprKind::Number(value) => Some(number_literal(*value, expected)),
            ExprKind::Boolean(value) => Some(typed::Expr {
                ty: Type::Boolean,
                kind: typed::ExprKind::Boolean(*value),
            }),
            ExprKind::Variable { id, name } => Some(self.read(*id, name)),
            ExprKind::Unary { op, operand } => self.unary(expr, *op, operand, expected),
            ExprKind::Binary { op, left, right } => {
                self.binary(expr.pos, *op, left, right, expected)
            }
            ExprKind::Call { callee, .. } => {
                let call = self.call(expr)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, format!("`{callee}` does not return a value"));
                }
                Some(call)
            }
            ExprKind::String(units) => Some(string_literal(units.clone())),
            ExprKind::Template { texts, values } => self.template(texts, values),
            ExprKind::Array(elements) => self.array_literal(expr.pos, elements, expected),
            ExprKind::Member { object, property } => self.member(expr.pos, object, property),
            ExprKind::Document { op, args } => {
                let call = self.document_call(expr.pos, *op, args)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, "this call does not return a value");
                }
                Some(call)
            }
            ExprKind::Global(name) => Some(typed::Expr {
                ty: self.globals[name].clone(),
                kind: typed::ExprKind::Global(name.clone()),
            }),
            ExprKind::Optional {
                object,
                id,
                name,
                body,
            } => {
                let chain = Chain {
                    object,
                    id: *id,
                    name,
                    body,
                };
                self.optional(expr.pos, chain, false)
            }
            ExprKind::NewCollection { set, ty, args } => {
                self.new_collection(expr.pos, *set, ty.as_ref(), args, expected)
            }
            // The literals handle their own.
            ExprKind::Spread(_) => self.fail(expr.pos, "`...` is not supported here"),
            ExprKind::This => self.this(expr.pos),
            ExprKind::Object(properties) => self.object_literal(expr.pos, properties, expected),
            ExprKind::New { class, args } => self.new_object(expr.pos, class, args),
            ExprKind::Index { object, index } => self.index(expr.pos, object, index),
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => {
                let call = self.method_call(expr.pos, object, method, args)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, format!("`{method}` does not return a value"));
                }
                Some(call)
            }
        }
    }
}
