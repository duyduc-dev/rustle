//! Copies of a generic function with its type parameters replaced by types.
//!
//! Every match here names all the kinds of expression and statement, so that a new
//! kind that holds a type cannot be forgotten.

use crate::ast::{Annotation, Arrow, Expr, ExprKind, Function, Param, Stmt, StmtKind, Type};
use std::collections::HashMap;

/// `function`, copied as `name`, with each type parameter replaced as `types` says.
pub fn instance(function: &Function, name: String, types: &HashMap<String, Type>) -> Function {
    let mut copy = function.clone();
    copy.name = name;
    copy.type_params.clear();
    let replace = Replace(types);
    replace.params(&mut copy.params);
    copy.return_type = replace.of(&copy.return_type);
    replace.stmts(&mut copy.body);
    copy
}

/// `ty` with each type parameter replaced as `types` says, those that it does not
/// mention staying as they are.
pub fn substituted(ty: &Type, types: &HashMap<String, Type>) -> Type {
    Replace(types).of(ty)
}

struct Replace<'a>(&'a HashMap<String, Type>);

impl Replace<'_> {
    fn of(&self, ty: &Type) -> Type {
        let list = |items: &[Type]| items.iter().map(|item| self.of(item)).collect();
        let boxed = |inner: &Type| Box::new(self.of(inner));
        match ty {
            Type::Param(name) => self.0.get(name).cloned().unwrap_or_else(|| ty.clone()),
            Type::Array(item, access) => Type::Array(boxed(item), *access),
            Type::Nullable(inner, nothing) => Type::Nullable(boxed(inner), *nothing),
            Type::Union(members) => Type::Union(list(members)),
            Type::Tuple(items) => Type::Tuple(list(items)),
            Type::Function { params, returns } => Type::Function {
                params: list(params),
                returns: boxed(returns),
            },
            Type::Map(key, value) => Type::Map(boxed(key), boxed(value)),
            Type::Record(value, key) => Type::Record(boxed(value), key.clone()),
            Type::WeakRef(target) => Type::WeakRef(boxed(target)),
            Type::Set(item) => Type::Set(boxed(item)),
            Type::Number
            | Type::I32
            | Type::Boolean
            | Type::String
            | Type::Text(_)
            | Type::Object(_)
            | Type::Tagged(_)
            | Type::Element
            | Type::Input
            | Type::KeyboardEvent
            | Type::SubmitEvent
            | Type::Error
            | Type::Enum(_)
            | Type::Void => ty.clone(),
        }
    }

    fn params(&self, params: &mut [Param]) {
        for param in params {
            param.ty = self.of(&param.ty);
        }
    }

    fn optional(&self, ty: &mut Option<Type>) {
        if let Some(ty) = ty {
            *ty = self.of(ty);
        }
    }

    fn exprs(&self, exprs: &mut [Expr]) {
        for expr in exprs {
            self.expr(expr);
        }
    }

    fn stmts(&self, stmts: &mut [Stmt]) {
        for stmt in stmts {
            self.stmt(stmt);
        }
    }

    fn arrow(&self, arrow: &mut Arrow) {
        self.params(&mut arrow.params);
        self.optional(&mut arrow.return_type);
        self.stmts(&mut arrow.body);
    }

    fn expr(&self, expr: &mut Expr) {
        match &mut expr.kind {
            ExprKind::Number(_)
            | ExprKind::Boolean(_)
            | ExprKind::String(_)
            | ExprKind::FunctionValue(_)
            | ExprKind::Global(_)
            | ExprKind::Undefined
            | ExprKind::NullOrUndefined
            | ExprKind::This
            | ExprKind::Null
            | ExprKind::EnumMember { .. }
            | ExprKind::Variable { .. } => {}
            ExprKind::Array(items) => self.exprs(items),
            ExprKind::Template { values, .. } => self.exprs(values),
            ExprKind::Arrow(arrow) => self.arrow(arrow),
            ExprKind::TypeofIs { value, .. } => self.expr(value),
            ExprKind::Apply { callee, args } => {
                self.expr(callee);
                self.exprs(args);
            }
            ExprKind::Member { object, .. } => self.expr(object),
            ExprKind::Document { args, .. }
            | ExprKind::Math { args, .. }
            | ExprKind::NumberOp { args, .. }
            | ExprKind::Console { args, .. }
            | ExprKind::New { args, .. }
            | ExprKind::Call { args, .. } => self.exprs(args),
            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            } => {
                self.expr(condition);
                self.expr(then_value);
                self.expr(else_value);
            }
            ExprKind::Optional { object, body, .. } => {
                self.expr(object);
                self.expr(body);
            }
            ExprKind::NewCollection { ty, args, .. } => {
                self.optional(ty);
                self.exprs(args);
            }
            ExprKind::Spread(inner)
            | ExprKind::Present(inner)
            | ExprKind::AsConst(inner)
            | ExprKind::ObjectView { object: inner, .. }
            | ExprKind::EnumName { index: inner, .. }
            | ExprKind::NewError { message: inner, .. }
            | ExprKind::InstanceOf { value: inner, .. }
            | ExprKind::Unary { operand: inner, .. } => self.expr(inner),
            ExprKind::Coalesce { left, right } | ExprKind::Binary { left, right, .. } => {
                self.expr(left);
                self.expr(right);
            }
            ExprKind::Defaulted {
                value, fallback, ..
            } => {
                self.expr(value);
                self.expr(fallback);
            }
            ExprKind::As { value, ty } => {
                self.expr(value);
                *ty = self.of(ty);
            }
            ExprKind::Object(properties) => {
                for property in properties {
                    self.expr(&mut property.value);
                }
            }
            ExprKind::In { key, object } => {
                self.expr(key);
                self.expr(object);
            }
            ExprKind::NewWeak { ty, value } => {
                self.optional(ty);
                self.expr(value);
            }
            ExprKind::Index { object, index } => {
                self.expr(object);
                self.expr(index);
            }
            ExprKind::MethodCall { object, args, .. } => {
                self.expr(object);
                self.exprs(args);
            }
            ExprKind::GenericCall {
                type_args, args, ..
            } => {
                for ty in type_args.iter_mut() {
                    *ty = self.of(ty);
                }
                self.exprs(args);
            }
        }
    }

    fn stmt(&self, stmt: &mut Stmt) {
        match &mut stmt.kind {
            StmtKind::Let { ty, value, .. } => {
                if let Annotation::Written(written) = ty {
                    *written = self.of(written);
                }
                self.expr(value);
            }
            StmtKind::Assign { value, .. }
            | StmtKind::AssignGlobal { value, .. }
            | StmtKind::Part { value, .. }
            | StmtKind::Call(value) => self.expr(value),
            StmtKind::AssignElement {
                object,
                index,
                value,
                ..
            } => {
                self.expr(object);
                self.expr(index);
                self.expr(value);
            }
            StmtKind::Delete { object, index } => {
                self.expr(object);
                self.expr(index);
            }
            StmtKind::AssignField { object, value, .. } => {
                self.expr(object);
                self.expr(value);
            }
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => {
                self.expr(condition);
                self.stmts(then_body);
                if let Some(body) = else_body {
                    self.stmts(body);
                }
            }
            StmtKind::Loop {
                init,
                condition,
                update,
                body,
            } => {
                self.stmts(init);
                if let Some(condition) = condition {
                    self.expr(condition);
                }
                if let Some(update) = update {
                    self.stmt(update);
                }
                self.stmts(body);
            }
            StmtKind::ForOf { iterable, body, .. } => {
                self.expr(iterable);
                self.stmts(body);
            }
            StmtKind::Block(body) => self.stmts(body),
            StmtKind::Switch { subject, cases, .. } => {
                self.expr(subject);
                for case in cases {
                    self.stmts(&mut case.body);
                }
            }
            StmtKind::Break | StmtKind::Continue => {}
            StmtKind::Return(value) => {
                if let Some(value) = value {
                    self.expr(value);
                }
            }
            StmtKind::Stop { message, .. } | StmtKind::Throw(message) => self.expr(message),
            StmtKind::Try { body, catch } => {
                self.stmts(body);
                self.stmts(&mut catch.body);
            }
            StmtKind::Finally { body, finalizer } => {
                self.stmts(body);
                self.stmts(finalizer);
            }
        }
    }
}
