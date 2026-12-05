//! Visits the variable names and arrow functions in code that is copied, so that
//! the copy can be told apart from the original.
//!
//! Every match here names all the kinds of expression and statement, so that a new
//! kind that holds a variable or an arrow function cannot be forgotten.

use crate::ast::{Arrow, BindingId, Expr, ExprKind, Function, Param, Stmt, StmtKind};

/// What to do with what a copy holds.
pub(crate) struct Rewrite<'a> {
    /// Given the id and the name of each variable, where it is declared or used.
    pub(crate) binding: &'a mut dyn FnMut(BindingId, &mut String),
    /// Given the number of each arrow function.
    pub(crate) arrow: &'a mut dyn FnMut(&mut usize),
}

impl Rewrite<'_> {
    pub(crate) fn function(&mut self, function: &mut Function) {
        self.params(&mut function.params);
        self.stmts(&mut function.body);
    }

    fn params(&mut self, params: &mut [Param]) {
        for param in params {
            (self.binding)(param.id, &mut param.name);
        }
    }

    fn exprs(&mut self, exprs: &mut [Expr]) {
        for expr in exprs {
            self.expr(expr);
        }
    }

    pub(crate) fn stmts(&mut self, stmts: &mut [Stmt]) {
        for stmt in stmts {
            self.stmt(stmt);
        }
    }

    fn arrow(&mut self, arrow: &mut Arrow) {
        (self.arrow)(&mut arrow.id);
        self.params(&mut arrow.params);
        for (id, name) in &mut arrow.captures {
            (self.binding)(*id, name);
        }
        self.stmts(&mut arrow.body);
    }

    pub(crate) fn expr(&mut self, expr: &mut Expr) {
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
            | ExprKind::DateNow
            | ExprKind::NewDate(None)
            | ExprKind::EnumMember { .. } => {}
            ExprKind::Variable { id, name } => (self.binding)(*id, name),
            ExprKind::Array(items)
            | ExprKind::NewDateParts(items)
            | ExprKind::DateStatic { args: items, .. } => self.exprs(items),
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
            | ExprKind::Call { args, .. }
            | ExprKind::New { args, .. }
            | ExprKind::NewCollection { args, .. }
            | ExprKind::GenericCall { args, .. } => self.exprs(args),
            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            } => {
                self.expr(condition);
                self.expr(then_value);
                self.expr(else_value);
            }
            ExprKind::Effect { effect, read, .. } => {
                self.stmt(effect);
                self.expr(read);
            }
            ExprKind::Optional {
                object,
                id,
                name,
                body,
            } => {
                self.expr(object);
                (self.binding)(*id, name);
                self.expr(body);
            }
            ExprKind::Spread(inner)
            | ExprKind::Present(inner)
            | ExprKind::AsConst(inner)
            | ExprKind::Freeze(inner)
            | ExprKind::ObjectView { object: inner, .. }
            | ExprKind::EnumName { index: inner, .. }
            | ExprKind::NewError { message: inner, .. }
            | ExprKind::NewRegExp { pattern: inner, .. }
            | ExprKind::NewDate(Some(inner))
            | ExprKind::InstanceOf { value: inner, .. }
            | ExprKind::As { value: inner, .. }
            | ExprKind::Satisfies { value: inner, .. }
            | ExprKind::NewWeak { value: inner, .. }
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
            ExprKind::Object(properties) => {
                for property in properties {
                    self.expr(&mut property.value);
                }
            }
            ExprKind::In { key, object } => {
                self.expr(key);
                self.expr(object);
            }
            ExprKind::Index { object, index } => {
                self.expr(object);
                self.expr(index);
            }
            ExprKind::MethodCall { object, args, .. }
            | ExprKind::GenericMethodCall { object, args, .. } => {
                self.expr(object);
                self.exprs(args);
            }
        }
    }

    fn stmt(&mut self, stmt: &mut Stmt) {
        match &mut stmt.kind {
            StmtKind::Let {
                id, name, value, ..
            }
            | StmtKind::Assign {
                id, name, value, ..
            }
            | StmtKind::Part { id, name, value } => {
                (self.binding)(*id, name);
                self.expr(value);
            }
            StmtKind::AssignGlobal { value, .. } | StmtKind::Call(value) => self.expr(value),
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
                ..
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
            StmtKind::ForOf {
                id,
                name,
                second,
                iterable,
                body,
                ..
            } => {
                (self.binding)(*id, name);
                if let Some((id, name)) = second {
                    (self.binding)(*id, name);
                }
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
            StmtKind::Break
            | StmtKind::Continue
            | StmtKind::BreakTo(_)
            | StmtKind::ContinueTo(_) => {}
            StmtKind::Return(value) => {
                if let Some(value) = value {
                    self.expr(value);
                }
            }
            StmtKind::Stop { message, .. } | StmtKind::Throw(message) => self.expr(message),
            StmtKind::Try { body, catch } => {
                self.stmts(body);
                if let Some((id, name)) = &mut catch.binding {
                    (self.binding)(*id, name);
                }
                self.stmts(&mut catch.body);
            }
            StmtKind::Finally { body, finalizer } => {
                self.stmts(body);
                self.stmts(finalizer);
            }
        }
    }
}
