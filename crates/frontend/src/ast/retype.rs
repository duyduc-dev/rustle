//! Visits every type written in a function or a declaration.
//!
//! Every match here names all the kinds of expression and statement, so that a new
//! kind that holds a type cannot be forgotten.

use crate::ast::{
    Annotation, Arrow, Expr, ExprKind, Function, Param, Stmt, StmtKind, Type, TypeDecl,
};

/// `ty` rebuilt, each part before the whole: `leaf` is given a type whose parts
/// are already done, and says what it becomes.
pub(crate) fn map_type(ty: &Type, leaf: &mut dyn FnMut(Type) -> Type) -> Type {
    let list = |items: &[Type], leaf: &mut dyn FnMut(Type) -> Type| -> Vec<Type> {
        items.iter().map(|item| map_type(item, leaf)).collect()
    };
    let rebuilt = match ty {
        Type::Array(item, access) => Type::Array(Box::new(map_type(item, leaf)), *access),
        Type::Nullable(inner, nothing) => Type::Nullable(Box::new(map_type(inner, leaf)), *nothing),
        Type::Union(members) => Type::Union(list(members, leaf)),
        Type::Tuple(items) => Type::Tuple(list(items, leaf)),
        Type::Applied(name, args) => Type::Applied(name.clone(), list(args, leaf)),
        Type::Function { params, returns } => Type::Function {
            params: list(params, leaf),
            returns: Box::new(map_type(returns, leaf)),
        },
        Type::Map(key, value) => Type::Map(
            Box::new(map_type(key, leaf)),
            Box::new(map_type(value, leaf)),
        ),
        Type::Record(value, key) => Type::Record(Box::new(map_type(value, leaf)), key.clone()),
        Type::WeakRef(target) => Type::WeakRef(Box::new(map_type(target, leaf))),
        Type::Set(item) => Type::Set(Box::new(map_type(item, leaf))),
        Type::Param(_)
        | Type::Number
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
        | Type::Rect
        | Type::Error
        | Type::RegExp
        | Type::Date
        | Type::Enum(_)
        | Type::Void
        | Type::Never => ty.clone(),
    };
    leaf(rebuilt)
}

/// Rewrites every type written in a function or declaration with `self.0`, which
/// is given a whole written type and does the rest of the work for it (`map_type`).
pub(crate) struct Retype<'a>(pub(crate) &'a mut dyn FnMut(&Type) -> Type);

impl Retype<'_> {
    fn of(&mut self, ty: &Type) -> Type {
        (self.0)(ty)
    }

    pub(crate) fn function(&mut self, function: &mut Function) {
        self.params(&mut function.params);
        function.return_type = self.of(&function.return_type);
        for (_, bound) in &mut function.bounds {
            *bound = self.of(bound);
        }
        self.stmts(&mut function.body);
    }

    /// The types of a class or interface, and the code in it.
    pub(crate) fn declaration(&mut self, declaration: &mut TypeDecl) {
        for ty in &mut declaration.implements_applied {
            *ty = self.of(ty);
        }
        for field in &mut declaration.fields {
            field.ty = self.of(&field.ty);
            if let Some(initializer) = &mut field.initializer {
                self.expr(initializer);
            }
        }
        if let Some(constructor) = &mut declaration.constructor {
            self.function(constructor);
        }
        for method in &mut declaration.methods {
            self.function(&mut method.function);
        }
    }

    fn params(&mut self, params: &mut [Param]) {
        for param in params {
            param.ty = self.of(&param.ty);
        }
    }

    fn optional(&mut self, ty: &mut Option<Type>) {
        if let Some(ty) = ty {
            *ty = self.of(ty);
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
        self.params(&mut arrow.params);
        self.optional(&mut arrow.return_type);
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
            | ExprKind::EnumMember { .. }
            | ExprKind::Variable { .. } => {}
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
            | ExprKind::Call { args, .. } => self.exprs(args),
            ExprKind::New {
                class,
                type_args,
                args,
            } => {
                if !type_args.is_empty() {
                    // The class and its types are one type.
                    match self.of(&Type::Applied(class.clone(), type_args.clone())) {
                        Type::Object(name) => {
                            *class = name;
                            type_args.clear();
                        }
                        Type::Applied(_, mapped) => *type_args = mapped,
                        _ => unreachable!("a generic class stays one"),
                    }
                }
                self.exprs(args);
            }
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
            | ExprKind::Freeze(inner)
            | ExprKind::ObjectView { object: inner, .. }
            | ExprKind::EnumName { index: inner, .. }
            | ExprKind::NewError { message: inner, .. }
            | ExprKind::NewRegExp { pattern: inner, .. }
            | ExprKind::NewDate(Some(inner))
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
            ExprKind::As { value, ty } | ExprKind::Satisfies { value, ty } => {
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
            ExprKind::GenericMethodCall {
                object,
                type_args,
                args,
                ..
            } => {
                self.expr(object);
                for ty in type_args.iter_mut() {
                    *ty = self.of(ty);
                }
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

    fn stmt(&mut self, stmt: &mut Stmt) {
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
                self.stmts(&mut catch.body);
            }
            StmtKind::Finally { body, finalizer } => {
                self.stmts(body);
                self.stmts(finalizer);
            }
        }
    }
}
