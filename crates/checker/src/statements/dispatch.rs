//! Checks one statement, handing each kind to its own method.

use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, StmtKind, Type};

impl Checker {
    /// Checks every statement. Failed ones are dropped, which is fine because
    /// the result is thrown away when there is any error.
    pub(crate) fn block(&mut self, statements: &[ast::Stmt]) -> Vec<typed::Stmt> {
        statements
            .iter()
            .filter_map(|statement| self.statement(statement))
            .collect()
    }

    pub(crate) fn statement(&mut self, statement: &ast::Stmt) -> Option<typed::Stmt> {
        let pos = statement.pos;
        let kind = match &statement.kind {
            StmtKind::Let {
                id,
                name,
                ty,
                value,
            } => self.declaration(*id, name, ty, value)?,
            StmtKind::Assign {
                id,
                name,
                op,
                value,
            } => self.variable_assignment(pos, *id, name, *op, value)?,
            StmtKind::AssignGlobal { name, op, value } => {
                self.global_assignment(pos, name, *op, value)?
            }
            StmtKind::AssignElement {
                object,
                index,
                op,
                value,
            } => self.element_assignment(pos, object, index, *op, value)?,
            StmtKind::Delete { object, index } => self.record_delete(pos, object, index)?,
            StmtKind::AssignField {
                object,
                field,
                op,
                value,
            } => self.field_assignment(pos, object, field, *op, value)?,
            StmtKind::Part { id, name, value } => self.part(*id, name, value)?,
            StmtKind::ForOf {
                id,
                name,
                second,
                iterable,
                body,
                label,
            } => labeled(
                self.for_of(*id, name, second.as_ref(), iterable, body)?,
                label,
            ),
            StmtKind::Call(call) => {
                let checked = self.call_statement(call)?;
                // What follows a call of a function that never returns is never run.
                if checked.ty == Type::Never {
                    self.exhaustive.insert(super::diverging_key(pos));
                }
                typed::StmtKind::Call(checked)
            }
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => self.if_statement(condition, then_body, else_body.as_deref())?,
            StmtKind::Loop {
                init,
                condition,
                update,
                body,
                label,
            } => labeled(
                self.loop_statement(init, condition.as_ref(), update.as_deref(), body)?,
                label,
            ),
            StmtKind::Block(body) => typed::StmtKind::Block(self.block(body)),
            StmtKind::Switch {
                id,
                subject,
                on_kind,
                plain,
                cases,
            } => {
                if let Some(field) = on_kind {
                    match plain {
                        Some(hidden) if self.is_plain_object(subject) => {
                            self.switch_on_property(pos, *id, subject, field, hidden, cases)?
                        }
                        _ => self.switch(pos, *id, subject, field, cases)?,
                    }
                } else {
                    self.text_switch(pos, *id, subject, cases)?
                }
            }
            StmtKind::Break => typed::StmtKind::Break,
            StmtKind::Continue => typed::StmtKind::Continue,
            StmtKind::BreakTo(label) => typed::StmtKind::BreakTo(label.clone()),
            StmtKind::ContinueTo(label) => typed::StmtKind::ContinueTo(label.clone()),
            StmtKind::Return(_) if self.constructor.is_some() => {
                return self.fail(pos, "`return` is not supported in a constructor");
            }
            StmtKind::Return(value) => {
                typed::StmtKind::Return(self.returned_value(pos, value.as_ref())?)
            }
            StmtKind::Stop { error, message } => typed::StmtKind::Stop {
                error,
                message: self.expect(message, &Type::String)?,
            },
            StmtKind::Throw(error) => self.throw(pos, error)?,
            StmtKind::Try { body, catch } => self.try_catch(body, catch)?,
            StmtKind::Finally { body, finalizer } => self.finally(body, finalizer)?,
        };
        Some(typed::Stmt {
            line: pos.line,
            kind,
        })
    }
}

/// Puts the label of the source on the loop that was made, or that ends the block
/// that was made.
fn labeled(mut kind: typed::StmtKind, name: &Option<String>) -> typed::StmtKind {
    fn put(kind: &mut typed::StmtKind, name: &Option<String>) {
        match kind {
            typed::StmtKind::Loop { label, .. } | typed::StmtKind::ForOf { label, .. } => {
                label.clone_from(name);
            }
            typed::StmtKind::Block(body) => {
                if let Some(last) = body.last_mut() {
                    put(&mut last.kind, name);
                }
            }
            _ => {}
        }
    }
    put(&mut kind, name);
    kind
}
