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
                label: None,
            },
            Statement::DoWhileStatement(node) => self.do_while(node, pos)?,
            Statement::SwitchStatement(node) => self.switch(node)?,
            Statement::ForStatement(node) => self.for_loop(node)?,
            Statement::ForOfStatement(node) => self.for_of(node)?,
            Statement::ForInStatement(node) => self.for_in(node)?,
            Statement::BreakStatement(node) => {
                let label = self.check_jump(span, "break", node.label.as_ref())?;
                label.map_or(StmtKind::Break, StmtKind::BreakTo)
            }
            Statement::ContinueStatement(node) => {
                let label = self.check_jump(span, "continue", node.label.as_ref())?;
                label.map_or(StmtKind::Continue, StmtKind::ContinueTo)
            }
            Statement::LabeledStatement(node) => return self.labeled(node, out),
            Statement::ReturnStatement(node) => StmtKind::Return(match &node.argument {
                Some(argument) => Some(self.expression(argument)?),
                None => None,
            }),
            Statement::ThrowStatement(node) => self.throw(node)?,
            Statement::TryStatement(node) => self.try_statement(node)?,
            Statement::FunctionDeclaration(node) => return self.nested_function(node, out),
            // Declared like one at the top level: its name is then a type for the
            // whole file, which `tsc` would not allow to be used outside the block.
            Statement::TSEnumDeclaration(node) => {
                self.declare_enum(node)?;
                return Ok(());
            }
            other => {
                let message = match other {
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

    /// `break` or `continue`, with the label it names. A jump to a label has to find
    /// a loop of that name around it, in this function.
    pub(crate) fn check_jump(
        &self,
        span: Span,
        keyword: &str,
        label: Option<&js::LabelIdentifier>,
    ) -> Lowered<Option<String>> {
        // `break` also leaves a `switch`.
        let leaves_switch = keyword == "break" && self.switch_depth > 0;
        let mut named = None;
        match label {
            Some(label) => {
                let wanted = label.name.as_str();
                let Some(&(_, depth)) = self.labels.iter().rev().find(|(name, _)| name == wanted)
                else {
                    let message = format!("there is no loop labeled `{wanted}` here");
                    return Err(self.error(span, message));
                };
                named = Some((wanted.to_string(), depth));
            }
            None if self.loop_depth == 0 && !leaves_switch => {
                return Err(self.error(span, format!("`{keyword}` is only allowed inside a loop")));
            }
            None => {}
        }
        // A `try` body is a block in Rust, and a jump cannot leave it.
        if let Some(&(loops, switches)) = self.try_bases.last() {
            let inside = match &named {
                // The loop it names began inside the `try`.
                Some((_, depth)) => *depth >= loops,
                None => {
                    self.loop_depth > loops || (keyword == "break" && self.switch_depth > switches)
                }
            };
            if !inside {
                let message = format!("`{keyword}` cannot leave a `try` body yet");
                let help = "set a flag in the `try` body and act on it after the statement";
                return Err(self.error(span, message).with_help(help));
            }
        }
        Ok(named.map(|(name, _)| name))
    }

    /// `name: for (...) { ... }`
    fn labeled(&mut self, node: &js::LabeledStatement, out: &mut Vec<Stmt>) -> Lowered<()> {
        let name = node.label.name.as_str();
        let is_loop = matches!(
            &node.body,
            Statement::ForStatement(_)
                | Statement::WhileStatement(_)
                | Statement::DoWhileStatement(_)
                | Statement::ForOfStatement(_)
                | Statement::ForInStatement(_)
        );
        if !is_loop {
            let message = format!("only a loop can have a label: write `{name}: for (...)`");
            return Err(self.error(node.span, message));
        }
        if self.labels.iter().any(|(taken, _)| taken == name) {
            let message = format!("the label `{name}` is already used by a loop around this one");
            return Err(self.error(node.span, message));
        }
        self.labels.push((name.to_string(), self.loop_depth));
        let before = out.len();
        let lowered = self.statement(&node.body, out);
        self.labels.pop();
        lowered?;
        match out.get_mut(before..).and_then(|made| made.last_mut()) {
            Some(statement) => name_loop(statement, name),
            None => unreachable!("a loop was lowered"),
        }
        Ok(())
    }
}

/// Puts the label on the loop that `statement` is, or ends with (a `do ... while`
/// is a block that declares its flag, then loops).
fn name_loop(statement: &mut Stmt, name: &str) {
    match &mut statement.kind {
        StmtKind::Loop { label, .. } | StmtKind::ForOf { label, .. } => {
            *label = Some(name.to_string());
        }
        StmtKind::Block(body) => {
            if let Some(last) = body.last_mut() {
                name_loop(last, name);
            }
        }
        _ => {}
    }
}
