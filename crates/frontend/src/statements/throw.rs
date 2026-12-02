//! `throw`, and `try` with `catch`.

use crate::ast::Stmt;
use crate::ast::{Catch, StmtKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, BindingPattern, Statement};
use std::collections::HashMap;

impl Lowerer {
    /// The statements of a block, in a scope of their own.
    fn scoped(&mut self, statements: &[Statement]) -> Lowered<Vec<Stmt>> {
        self.scopes.push(HashMap::new());
        self.predeclare_all(statements)?;
        let mut out = Vec::new();
        for statement in statements {
            self.statement(statement, &mut out)?;
        }
        self.scopes.pop();
        Ok(out)
    }

    /// `throw error;`, where `error` is any `Error` value. The checker sees to it that
    /// it is one.
    pub(crate) fn throw(&mut self, node: &js::ThrowStatement) -> Lowered<StmtKind> {
        Ok(StmtKind::Throw(Box::new(self.expression(&node.argument)?)))
    }

    /// `try { ... } catch (e) { ... }`. The caught error is named, or not at all.
    pub(crate) fn try_statement(&mut self, node: &js::TryStatement) -> Lowered<StmtKind> {
        if node.finalizer.is_some() {
            let help = "put what has to happen last after the `try`, and again in the `catch`";
            return Err(self
                .error(node.span, "`finally` is not supported yet")
                .with_help(help));
        }
        let Some(handler) = &node.handler else {
            return Err(self.error(node.span, "a `try` needs a `catch`"));
        };
        self.try_bases.push((self.loop_depth, self.switch_depth));
        let body = self.scoped(&node.block.body);
        self.try_bases.pop();
        let body = body?;
        self.scopes.push(HashMap::new());
        let binding = match &handler.param {
            None => None,
            Some(param) => match &param.pattern {
                BindingPattern::BindingIdentifier(id) => {
                    let name = id.name.as_str();
                    let bound = self.declare(name, true, id.span)?;
                    self.mark_initialized(name);
                    Some((bound, name.to_string()))
                }
                _ => {
                    self.scopes.pop();
                    let message = "the error that `catch` names must be a plain name";
                    return Err(self.error(param.span, message));
                }
            },
        };
        let handled = self.scoped(&handler.body.body);
        self.scopes.pop();
        Ok(StmtKind::Try {
            body,
            catch: Catch {
                binding,
                body: handled?,
            },
        })
    }
}
