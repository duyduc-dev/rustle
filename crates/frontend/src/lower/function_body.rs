//! The parameters and body of any function that is declared.

use crate::ast::{Function, Pos, Stmt, StmtKind, Type};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast as js;
use std::collections::HashMap;

/// What a function says before its parameters and body.
pub(crate) struct Head {
    pub(crate) name: String,
    /// JavaScript can call it.
    pub(crate) exported: bool,
    pub(crate) pos: Pos,
    pub(crate) return_type: Type,
}

/// The body of a function, as written.
// `<'a, 'b>` are lifetimes: this only borrows nodes from the parsed tree.
#[derive(Clone, Copy)]
pub(crate) enum Body<'a, 'b> {
    /// `{ ... }`
    Block(&'b js::FunctionBody<'a>),
    /// `=> expression`
    Value(&'b js::Expression<'a>),
    /// An `abstract` method: only its signature is written.
    Absent,
    /// What a local function holds until its declaration is reached: it stops the
    /// program, so that it is never run.
    Placeholder,
}

impl<'a, 'b> Body<'a, 'b> {
    pub(crate) fn of(body: &'b js::ArrowFunctionBody<'a>) -> Body<'a, 'b> {
        match body {
            js::ArrowFunctionBody::FunctionBody(block) => Body::Block(block),
            concise => Body::Value(concise.as_expression().expect("not a block")),
        }
    }
}

impl Lowerer {
    /// The parameters and body of a function whose first line is understood.
    pub(crate) fn finish_function(
        &mut self,
        head: Head,
        written: &js::FormalParameters,
        body: Body,
    ) -> Lowered<Function> {
        // Before this function's own variables are started on.
        let in_class = std::mem::take(&mut self.in_class);
        let defaults = self.defaults(written)?;
        self.in_class = in_class;
        self.begin_function();
        self.scopes.push(HashMap::new());

        let mut params = Vec::new();
        let mut statements = Vec::new();
        for (param, default) in written.items.iter().zip(&defaults) {
            params.push(self.param(param, default.clone(), &mut statements, None)?);
        }
        if let Some(rest) = &written.rest {
            params.push(self.rest_param(rest, &defaults, head.exported)?);
        }

        // Parameters and the body's top-level variables share one scope.
        self.function_body(body, Some(&head.return_type), &mut statements)?;
        self.scopes.pop();
        statements.splice(0..0, std::mem::take(&mut self.copies));

        Ok(Function {
            name: head.name,
            type_params: self.type_params.clone(),
            bounds: Vec::new(),
            exported: head.exported,
            params,
            return_type: head.return_type,
            body: statements,
            pos: head.pos,
            reassigned: self.reassigned.clone(),
            captured: self.captured.clone(),
            assigned_by_closures: self.assigned_by_closures.clone(),
        })
    }

    /// What a function or an arrow function does. An arrow function may write
    /// no return type.
    pub(crate) fn function_body(
        &mut self,
        body: Body,
        return_type: Option<&Type>,
        statements: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        match body {
            Body::Block(block) => {
                if let Some(directive) = block.directives.first() {
                    return Err(self.error(directive.span, "directives are not supported"));
                }
                self.predeclare_all(&block.statements)?;
                for statement in &block.statements {
                    self.statement(statement, statements)?;
                }
            }
            Body::Absent => {}
            Body::Placeholder => {
                let pos = self.position(oxc_span::SPAN);
                let message = "a local function was called before its declaration".to_string();
                statements.push(Stmt {
                    pos,
                    kind: StmtKind::Stop {
                        error: "Error",
                        message: Box::new(crate::ast::Expr {
                            pos,
                            kind: crate::ast::ExprKind::String(message.encode_utf16().collect()),
                        }),
                    },
                });
            }
            // `=> expression` returns it, or just does it if nothing is returned.
            Body::Value(expression) if return_type == Some(&Type::Void) => {
                statements.push(self.effect(expression)?);
            }
            Body::Value(expression) => {
                let value = self.expression(expression)?;
                statements.push(Stmt {
                    pos: value.pos,
                    kind: StmtKind::Return(Some(value)),
                });
            }
        }
        Ok(())
    }
}
