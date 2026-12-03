//! Lowers one statement, and blocks of them.

use crate::ast::Stmt;
use crate::ast::StmtKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, Statement};
use oxc_span::{GetSpan, Span};
use std::collections::HashMap;

impl Lowerer {
    /// Lowers one source statement. It can produce zero statements (`;`) or
    /// several (`let a: number = 1, b: number = 2;`).
    pub(crate) fn statement(&mut self, statement: &Statement, out: &mut Vec<Stmt>) -> Lowered<()> {
        let span = statement.span();
        let pos = self.position(span);
        // Only the first statement of a constructor may be `super(...)`.
        let first = std::mem::take(&mut self.super_first);
        if let Statement::ExpressionStatement(node) = statement
            && let js::Expression::CallExpression(call) = &node.expression
            && matches!(call.callee, js::Expression::Super(_))
        {
            return self.super_call(call, first, out);
        }
        let kind = match statement {
            Statement::EmptyStatement(_) => return Ok(()),
            Statement::VariableDeclaration(declaration) => {
                return self.declaration(declaration, out);
            }
            Statement::ExpressionStatement(node) => {
                out.push(self.effect(&node.expression)?);
                return Ok(());
            }
            Statement::BlockStatement(block) => {
                self.scopes.push(HashMap::new());
                self.predeclare_all(&block.body)?;
                let mut body = Vec::new();
                for inner in &block.body {
                    self.statement(inner, &mut body)?;
                }
                self.scopes.pop();
                StmtKind::Block(body)
            }
            Statement::IfStatement(node) => StmtKind::If {
                condition: self.expression(&node.test)?,
                then_body: self.body(&node.consequent)?,
                else_body: match &node.alternate {
                    Some(alternate) => Some(self.body(alternate)?),
                    None => None,
                },
            },
            Statement::WhileStatement(node) => StmtKind::Loop {
                init: Vec::new(),
                condition: Some(self.expression(&node.test)?),
                update: None,
                body: self.loop_body(&node.body)?,
            },
            Statement::DoWhileStatement(node) => self.do_while(node, pos)?,
            Statement::SwitchStatement(node) => self.switch(node)?,
            Statement::ForStatement(node) => self.for_loop(node)?,
            Statement::ForOfStatement(node) => self.for_of(node)?,
            Statement::ForInStatement(node) => self.for_in(node)?,
            Statement::BreakStatement(node) => {
                self.check_jump(span, "break", node.label.is_some())?;
                StmtKind::Break
            }
            Statement::ContinueStatement(node) => {
                self.check_jump(span, "continue", node.label.is_some())?;
                StmtKind::Continue
            }
            Statement::ReturnStatement(node) => StmtKind::Return(match &node.argument {
                Some(argument) => Some(self.expression(argument)?),
                None => None,
            }),
            Statement::ThrowStatement(node) => self.throw(node)?,
            Statement::TryStatement(node) => self.try_statement(node)?,
            other => {
                let message = match other {
                    Statement::LabeledStatement(_) => "labels are not supported",
                    Statement::FunctionDeclaration(_) => "nested functions are not supported yet",
                    Statement::ClassDeclaration(_) => "classes are not supported yet",
                    _ => "this statement is not supported",
                };
                return Err(self.error(span, message));
            }
        };
        out.push(Stmt { pos, kind });
        Ok(())
    }

    /// Statements that share the innermost scope.
    pub(crate) fn statements(&mut self, statements: &[Statement]) -> Lowered<Vec<Stmt>> {
        self.predeclare_all(statements)?;
        let mut out = Vec::new();
        for statement in statements {
            self.statement(statement, &mut out)?;
        }
        Ok(out)
    }

    /// The body of an `if` or a loop: its own scope, braces or not.
    pub(crate) fn body(&mut self, statement: &Statement) -> Lowered<Vec<Stmt>> {
        self.scopes.push(HashMap::new());
        let mut out = Vec::new();
        if let Statement::BlockStatement(block) = statement {
            self.predeclare_all(&block.body)?;
            for inner in &block.body {
                self.statement(inner, &mut out)?;
            }
        } else {
            self.statement(statement, &mut out)?;
        }
        self.scopes.pop();
        Ok(out)
    }

    pub(crate) fn check_jump(&self, span: Span, keyword: &str, labeled: bool) -> Lowered<()> {
        if labeled {
            return Err(self.error(span, "labels are not supported"));
        }
        // `break` also leaves a `switch`.
        let leaves_switch = keyword == "break" && self.switch_depth > 0;
        if self.loop_depth == 0 && !leaves_switch {
            return Err(self.error(span, format!("`{keyword}` is only allowed inside a loop")));
        }
        // A `try` body is a block in Rust, and a jump cannot leave it.
        if let Some(&(loops, switches)) = self.try_bases.last() {
            let inside =
                self.loop_depth > loops || (keyword == "break" && self.switch_depth > switches);
            if !inside {
                let message = format!("`{keyword}` cannot leave a `try` body yet");
                let help = "set a flag in the `try` body and act on it after the statement";
                return Err(self.error(span, message).with_help(help));
            }
        }
        Ok(())
    }
}
