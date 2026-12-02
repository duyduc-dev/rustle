//! The function that creates an instance of a class: field initializers, then
//! the constructor body.

use crate::objects::{Construction, local};
use crate::state::Checker;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, AssignOp, ExprKind, Pos, StmtKind, Type};

impl Checker {
    pub(crate) fn constructor(&mut self, declaration: &ast::TypeDecl) -> typed::Function {
        let written = declaration.constructor.as_ref();
        self.start_constructor(declaration);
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
            self.constructor_statement(declaration, statement, &mut body);
        }
        self.finish_constructor(declaration, pos, &mut body);

        typed::Function {
            name: "new".to_string(),
            exported: false,
            params: written.map_or(Vec::new(), |function| self.params(&function.params)),
            return_type: Type::Object(declaration.name.clone()),
            body,
            line: pos.line,
        }
    }

    /// Resets what is known, for the body of a constructor.
    fn start_constructor(&mut self, declaration: &ast::TypeDecl) {
        match &declaration.constructor {
            Some(function) => self.enter(function),
            None => {
                self.forget_variables();
                self.variables.clear();
                self.add_global_variables();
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
    }

    fn constructor_statement(
        &mut self,
        declaration: &ast::TypeDecl,
        statement: &ast::Stmt,
        body: &mut Vec<typed::Stmt>,
    ) {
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
            self.complete_if_ready(declaration, statement.pos.line, body);
            return;
        }
        body.extend(self.statement(statement));
    }

    /// Reports fields never set, and ends the body by returning `this`.
    fn finish_constructor(
        &mut self,
        declaration: &ast::TypeDecl,
        pos: Pos,
        body: &mut Vec<typed::Stmt>,
    ) {
        let construction = self.constructor.take().expect("set when started");
        // In declaration order, so the errors come out the same every time.
        for field in &declaration.fields {
            if construction.unset.contains(&field.name) {
                let message = if declaration.constructor.is_some() {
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
        for statement in body.iter_mut() {
            if let typed::StmtKind::Let { name, mutable, .. } = &mut statement.kind
                && construction.changed.contains(name)
            {
                *mutable = true;
            }
        }
        body.push(typed::Stmt {
            line: pos.line,
            kind: typed::StmtKind::Return(Some(typed::Expr {
                ty: Type::Object(declaration.name.clone()),
                kind: typed::ExprKind::This,
            })),
        });
    }
}
