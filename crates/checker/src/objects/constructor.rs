//! Classes and their constructors.

use crate::state::Checker;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, AssignOp, ExprKind, StmtKind, Type, TypeKind};

/// The state of the constructor being checked.
pub(crate) struct Construction {
    /// Fields without a value so far. Empty once `this` exists.
    pub(crate) unset: HashSet<String>,
    /// Set once `this` has been created.
    pub(crate) complete: bool,
    /// Locals standing in for fields that are assigned a second time.
    pub(crate) changed: HashSet<String>,
}

/// The local variable that holds a field while a constructor runs.
pub(crate) fn field_local(field: &str) -> String {
    format!("__this_{field}")
}

/// `let __this_field = value;`
pub(crate) fn local(line: usize, field: &str, ty: &Type, value: typed::Expr) -> typed::Stmt {
    typed::Stmt {
        line,
        kind: typed::StmtKind::Let {
            name: field_local(field),
            ty: ty.clone(),
            mutable: false,
            shared: false,
            value,
        },
    }
}

impl Checker {
    pub(crate) fn type_declaration(&mut self, declaration: &ast::TypeDecl) -> typed::TypeDecl {
        let is_class = declaration.kind == TypeKind::Class;
        self.class = is_class.then(|| declaration.name.clone());
        let constructor = is_class.then(|| self.constructor(declaration));
        let methods = declaration
            .methods
            .iter()
            .map(|method| self.function(&method.function))
            .collect();
        self.class = None;
        typed::TypeDecl {
            name: declaration.name.clone(),
            tag: declaration.tag.clone(),
            line: declaration.pos.line,
            fields: declaration
                .fields
                .iter()
                .map(|field| typed::Field {
                    name: field.name.clone(),
                    ty: field.ty.clone(),
                    line: field.pos.line,
                })
                .collect(),
            constructor,
            methods,
        }
    }

    /// Builds the function that creates an instance: field initializers, then the
    /// constructor body.
    pub(crate) fn constructor(&mut self, declaration: &ast::TypeDecl) -> typed::Function {
        let written = declaration.constructor.as_ref();
        match written {
            Some(function) => self.enter(function),
            None => {
                self.variables.clear();
                self.reassigned.clear();
                self.narrowed.clear();
                self.shared.clear();
                self.assigned_by_closures.clear();
            }
        }
        self.function_name = "a constructor".to_string();
        self.return_type = Type::Void;
        self.constructor = Some(Construction {
            unset: declaration
                .fields
                .iter()
                .filter(|field| field.initializer.is_none())
                .map(|field| field.name.clone())
                .collect(),
            complete: false,
            changed: HashSet::new(),
        });
        let pos = written.map_or(declaration.pos, |function| function.pos);

        let mut body = Vec::new();
        for field in &declaration.fields {
            if let Some(initializer) = &field.initializer
                && let Some(value) = self.expect(initializer, &field.ty)
            {
                body.push(local(field.pos.line, &field.name, &field.ty, value));
            }
        }
        self.complete_if_ready(declaration, pos.line, &mut body);

        for statement in written.map_or(&[][..], |function| &function.body) {
            // `this.field = value` directly in the body gives a field its first
            // value.
            if let StmtKind::AssignField {
                object,
                field,
                op: AssignOp::Set,
                value,
            } = &statement.kind
                && matches!(object.kind, ExprKind::This)
                && self.is_unset(field)
            {
                let ty = self.field_type(&declaration.name, field);
                if let Some(value) = self.expect(value, &ty) {
                    body.push(local(statement.pos.line, field, &ty, value));
                }
                if let Some(construction) = &mut self.constructor {
                    construction.unset.remove(field);
                }
                self.complete_if_ready(declaration, statement.pos.line, &mut body);
                continue;
            }
            body.extend(self.statement(statement));
        }

        let construction = self.constructor.take().expect("set above");
        // In declaration order, so the errors come out the same every time.
        for field in &declaration.fields {
            if construction.unset.contains(&field.name) {
                let message = if written.is_some() {
                    format!("field `{}` is never set in the constructor", field.name)
                } else {
                    format!(
                        "field `{}` needs an initial value, or a constructor that sets it",
                        field.name
                    )
                };
                self.fail::<()>(pos, message);
            }
        }
        // Only now is it known which stand-ins change after their first value.
        for statement in &mut body {
            if let typed::StmtKind::Let { name, mutable, .. } = &mut statement.kind
                && construction.changed.contains(name)
            {
                *mutable = true;
            }
        }
        let class = Type::Object(declaration.name.clone());
        body.push(typed::Stmt {
            line: pos.line,
            kind: typed::StmtKind::Return(Some(typed::Expr {
                ty: class.clone(),
                kind: typed::ExprKind::This,
            })),
        });
        typed::Function {
            name: "new".to_string(),
            exported: false,
            params: written.map_or(Vec::new(), |function| self.params(&function.params)),
            return_type: class,
            body,
            line: pos.line,
        }
    }

    /// Once every field has a value, creates `this`.
    pub(crate) fn complete_if_ready(
        &mut self,
        declaration: &ast::TypeDecl,
        line: usize,
        body: &mut Vec<typed::Stmt>,
    ) {
        let Some(construction) = &mut self.constructor else {
            return;
        };
        if construction.complete || !construction.unset.is_empty() {
            return;
        }
        construction.complete = true;
        let fields = declaration
            .fields
            .iter()
            .map(|field| {
                let value = typed::Expr {
                    ty: field.ty.clone(),
                    kind: typed::ExprKind::Variable(field_local(&field.name)),
                };
                (field.name.clone(), value)
            })
            .collect();
        body.push(typed::Stmt {
            line,
            kind: typed::StmtKind::Construct {
                class: declaration.name.clone(),
                fields,
            },
        });
    }

    /// Is this a constructor that has not created `this` yet?
    pub(crate) fn building(&self) -> bool {
        self.constructor
            .as_ref()
            .is_some_and(|construction| !construction.complete)
    }

    pub(crate) fn is_unset(&self, field: &str) -> bool {
        self.constructor
            .as_ref()
            .is_some_and(|construction| construction.unset.contains(field))
    }
}
