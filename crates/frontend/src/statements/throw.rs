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

    /// `try { ... } catch (e) { ... } finally { ... }`. The caught error is named,
    /// or not at all.
    pub(crate) fn try_statement(&mut self, node: &js::TryStatement) -> Lowered<StmtKind> {
        let pos = self.position(node.span);
        let Some(finalizer) = &node.finalizer else {
            return self.try_catch(node);
        };
        // Everything up to the `finally` is a block in Rust, which a jump cannot
        // leave, and so is the `finally`, which is copied before each `return`.
        self.try_bases.push((self.loop_depth, self.switch_depth));
        let body = if node.handler.is_some() {
            self.try_catch(node).map(|kind| vec![Stmt { pos, kind }])
        } else {
            self.scoped(&node.block.body)
        };
        let finalizer = body.and_then(|body| Ok((body, self.scoped(&finalizer.body)?)));
        self.try_bases.pop();
        let (body, finalizer) = finalizer?;
        Ok(StmtKind::Finally { body, finalizer })
    }

    /// `try { ... } catch (e) { ... }`
    fn try_catch(&mut self, node: &js::TryStatement) -> Lowered<StmtKind> {
        let handler = node.handler.as_ref().expect("the caller has seen it");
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
