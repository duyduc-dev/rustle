//! The type checker.
//!
//! Goal: whatever it accepts, `rustc` accepts too. A `rustc` error in generated
//! code is a bug in tsrs.
//!
//! Errors are collected rather than returned at once, so one run reports them
//! all. A check that fails records an error and returns `None`. Whoever uses
//! that result gives up quietly (with `?`), so one mistake is reported once.

mod expressions;
pub mod typed;

use std::collections::{HashMap, HashSet};

use tsrs_frontend::Diagnostic;
use tsrs_frontend::ast::{self, BindingId, ExprKind, Pos, StmtKind, Type};

/// What a call to a function must look like.
struct Signature {
    params: Vec<Type>,
    return_type: Type,
}

struct Checker {
    file: String,
    signatures: HashMap<String, Signature>,
    errors: Vec<Diagnostic>,
    // The fields below describe the function being checked.
    function_name: String,
    return_type: Type,
    variables: HashMap<BindingId, Type>,
    reassigned: HashSet<BindingId>,
}

/// Checks a whole file. On failure, returns every type error, in source order.
pub fn check(program: &ast::Program) -> Result<typed::Program, Vec<Diagnostic>> {
    let signatures = program
        .functions
        .iter()
        .map(|function| {
            let signature = Signature {
                params: function.params.iter().map(|param| param.ty).collect(),
                return_type: function.return_type,
            };
            (function.name.clone(), signature)
        })
        .collect();
    let mut checker = Checker {
        file: program.file_name.clone(),
        signatures,
        errors: Vec::new(),
        function_name: String::new(),
        return_type: Type::Void,
        variables: HashMap::new(),
        reassigned: HashSet::new(),
    };

    let functions = program
        .functions
        .iter()
        .map(|function| checker.function(function))
        .collect();

    if checker.errors.is_empty() {
        Ok(typed::Program {
            file_name: program.file_name.clone(),
            functions,
        })
    } else {
        checker
            .errors
            .sort_by_key(|error| (error.line, error.column));
        Err(checker.errors)
    }
}

impl Checker {
    /// Records an error. Returns `None` so callers can write
    /// `return self.fail(...)`.
    fn fail<T>(&mut self, pos: Pos, message: impl Into<String>) -> Option<T> {
        self.errors.push(Diagnostic::new(&self.file, pos, message));
        None
    }

    fn fail_with_help<T>(
        &mut self,
        pos: Pos,
        message: impl Into<String>,
        help: impl Into<String>,
    ) -> Option<T> {
        self.errors
            .push(Diagnostic::new(&self.file, pos, message).with_help(help));
        None
    }

    fn function(&mut self, function: &ast::Function) -> typed::Function {
        self.function_name = function.name.clone();
        self.return_type = function.return_type;
        self.reassigned = function.reassigned.clone();
        self.variables = function
            .params
            .iter()
            .map(|param| (param.id, param.ty))
            .collect();

        let body = self.block(&function.body);

        if function.return_type != Type::Void && !always_returns(&function.body) {
            self.fail_with_help::<()>(
                function.pos,
                format!(
                    "function `{}` does not return a value on every path",
                    function.name
                ),
                "add a `return` at the end of the function",
            );
        }

        typed::Function {
            name: function.name.clone(),
            exported: function.exported,
            params: function
                .params
                .iter()
                .map(|param| typed::Param {
                    name: param.name.clone(),
                    ty: param.ty,
                    mutable: self.reassigned.contains(&param.id),
                })
                .collect(),
            return_type: function.return_type,
            body,
            line: function.pos.line,
        }
    }

    /// Checks every statement. Failed ones are dropped, which is fine because
    /// the result is thrown away when there is any error.
    fn block(&mut self, statements: &[ast::Stmt]) -> Vec<typed::Stmt> {
        statements
            .iter()
            .filter_map(|statement| self.statement(statement))
            .collect()
    }

    fn statement(&mut self, statement: &ast::Stmt) -> Option<typed::Stmt> {
        let pos = statement.pos;
        let kind = match &statement.kind {
            StmtKind::Let {
                id,
                name,
                ty,
                value,
            } => {
                // Recorded first, so later uses are checked even if this fails.
                self.variables.insert(*id, *ty);
                typed::StmtKind::Let {
                    name: name.clone(),
                    ty: *ty,
                    mutable: self.reassigned.contains(id),
                    value: self.expect(value, *ty)?,
                }
            }
            StmtKind::Assign {
                id,
                name,
                op,
                value,
            } => typed::StmtKind::Assign {
                name: name.clone(),
                op: *op,
                value: self.assigned_value(pos, *id, name, *op, value)?,
            },
            StmtKind::Call(call) => typed::StmtKind::Call(self.call_statement(call)?),
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => {
                // Check all three parts before giving up on any of them.
                let condition = self.condition(condition);
                let then_body = self.block(then_body);
                let else_body = else_body.as_ref().map(|body| self.block(body));
                typed::StmtKind::If {
                    condition: condition?,
                    then_body,
                    else_body,
                }
            }
            StmtKind::Loop {
                init,
                condition,
                update,
                body,
            } => {
                let init = self.block(init);
                let condition = condition.as_ref().map(|c| self.condition(c));
                let body = self.block(body);
                let update = update.as_ref().map(|u| self.statement(u));
                typed::StmtKind::Loop {
                    init,
                    condition: match condition {
                        Some(checked) => Some(checked?),
                        None => None,
                    },
                    update: match update {
                        Some(checked) => Some(Box::new(checked?)),
                        None => None,
                    },
                    body,
                }
            }
            StmtKind::Block(body) => typed::StmtKind::Block(self.block(body)),
            StmtKind::Break => typed::StmtKind::Break,
            StmtKind::Continue => typed::StmtKind::Continue,
            StmtKind::Return(value) => {
                typed::StmtKind::Return(self.returned_value(pos, value.as_ref())?)
            }
        };
        Some(typed::Stmt {
            line: pos.line,
            kind,
        })
    }

    /// The right-hand side of `=`, `+=`, `++` and friends.
    fn assigned_value(
        &mut self,
        pos: Pos,
        id: BindingId,
        name: &str,
        op: ast::AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::Expr> {
        let target = self.variables[&id];
        if target == Type::String && op != ast::AssignOp::Set {
            if op != ast::AssignOp::Add {
                return self.fail(
                    pos,
                    format!("`{name}` is a `string`, so it can only be assigned with `=` or `+=`"),
                );
            }
            // As with `+`, numbers and booleans are turned into text.
            return self.text(value);
        }
        if op != ast::AssignOp::Set {
            if target == Type::Boolean {
                return self.fail(
                    pos,
                    format!("`{name}` is a `boolean`, so it can only be assigned with `=`"),
                );
            }
            if target == Type::I32 && op == ast::AssignOp::Divide {
                return self.fail_with_help(
                    pos,
                    format!(
                        "`/=` produces a `number`, which cannot be stored in the `i32` variable `{name}`"
                    ),
                    format!("write `{name} = toI32({name} / ...)`"),
                );
            }
        }
        self.expect(value, target)
    }

    /// `Option<Option<..>>`: the outer `None` means an error was reported, the
    /// inner one is a plain `return;`.
    fn returned_value(
        &mut self,
        pos: Pos,
        value: Option<&ast::Expr>,
    ) -> Option<Option<typed::Expr>> {
        let expected = self.return_type;
        match value {
            None if expected == Type::Void => Some(None),
            None => self.fail(
                pos,
                format!("`return` needs a value of type `{}`", type_name(expected)),
            ),
            Some(value) if expected == Type::Void => {
                // `return log();` is fine when `log` returns nothing either.
                if let ExprKind::Call { .. } = value.kind {
                    let call = self.call(value)?;
                    if call.ty == Type::Void {
                        return Some(Some(call));
                    }
                }
                let message = format!(
                    "function `{}` returns `void`, so `return` cannot have a value",
                    self.function_name
                );
                self.fail(value.pos, message)
            }
            Some(value) => Some(Some(self.expect(value, expected)?)),
        }
    }
}

/// Does every path through these statements end in `return` (or never end)?
///
/// This must not be more generous than `rustc`, or accepted code would fail to
/// compile.
fn always_returns(statements: &[ast::Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Return(_) => true,
        StmtKind::Block(body) => always_returns(body),
        StmtKind::If {
            then_body,
            else_body: Some(else_body),
            ..
        } => always_returns(then_body) && always_returns(else_body),
        // `while (true)` and `for (;;)` only end through `break` or `return`.
        StmtKind::Loop {
            condition, body, ..
        } => {
            let endless = condition
                .as_ref()
                .is_none_or(|c| matches!(c.kind, ExprKind::Boolean(true)));
            endless && !has_break(body)
        }
        _ => false,
    })
}

/// Is there a `break` that leaves the loop owning these statements?
fn has_break(statements: &[ast::Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Break => true,
        StmtKind::Block(body) => has_break(body),
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => has_break(then_body) || else_body.as_deref().is_some_and(has_break),
        // A `break` in a nested loop leaves that loop.
        _ => false,
    })
}

/// How a type is written in source.
pub fn type_name(ty: Type) -> &'static str {
    match ty {
        Type::Number => "number",
        Type::I32 => "i32",
        Type::Boolean => "boolean",
        Type::String => "string",
        Type::Void => "void",
    }
}
