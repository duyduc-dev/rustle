//! Checks one statement.

use crate::narrow;
use crate::state::Checker;
use crate::statements::has_break;
use crate::type_name::type_name;
use crate::typed;
use std::collections::HashSet;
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
            } => {
                // Recorded first, so later uses are checked even if this fails.
                self.variables.insert(*id, ty.clone());
                let checked = self.expect(value, ty);
                self.note_assigned(*id, value, checked.as_ref());
                typed::StmtKind::Let {
                    name: name.clone(),
                    ty: ty.clone(),
                    mutable: self.reassigned.contains(id) && !self.shared.contains(id),
                    shared: self.shared.contains(id),
                    value: checked?,
                }
            }
            StmtKind::Assign {
                id,
                name,
                op,
                value,
            } => self.variable_assignment(pos, *id, name, *op, value)?,
            StmtKind::AssignElement {
                object,
                index,
                op,
                value,
            } => self.element_assignment(pos, object, index, *op, value)?,
            StmtKind::AssignField {
                object,
                field,
                op,
                value,
            } => self.field_assignment(pos, object, field, *op, value)?,
            StmtKind::ForOf {
                id,
                name,
                iterable,
                body,
            } => {
                let iterable_pos = iterable.pos;
                let iterable_ast = iterable;
                let iterable = self.iterable(iterable)?;
                if matches!(iterable.ty, Type::Nullable(_)) {
                    return self.may_be_null(iterable_ast, &iterable.ty);
                }
                let Type::Array(element) = &iterable.ty else {
                    let found = type_name(&iterable.ty);
                    return self.fail(
                        iterable_pos,
                        format!("`for ... of` works on arrays, found `{found}`"),
                    );
                };
                self.variables.insert(*id, (**element).clone());
                let mut in_loop = HashSet::new();
                narrow::assigned(body, &mut in_loop);
                let entry = narrow::without(&self.narrowed, &in_loop);
                self.narrowed = entry.clone();
                let checked_body = self.block(body);
                self.narrowed = entry;
                typed::StmtKind::ForOf {
                    name: name.clone(),
                    mutable: self.reassigned.contains(id) && !self.shared.contains(id),
                    shared: self.shared.contains(id),
                    iterable,
                    body: checked_body,
                }
            }
            StmtKind::Call(call) => typed::StmtKind::Call(self.call_statement(call)?),
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => {
                // Check all three parts before giving up on any of them.
                let facts = self.facts(condition);
                let condition = self.condition(condition);
                let before = self.narrowed.clone();

                self.narrowed = narrow::both(&before, &facts.when_true);
                let checked_then = self.block(then_body);
                let after_then = std::mem::take(&mut self.narrowed);

                self.narrowed = narrow::both(&before, &facts.when_false);
                let checked_else = else_body.as_ref().map(|body| self.block(body));
                let after_else = std::mem::take(&mut self.narrowed);

                // What follows is reached only from the branches that do not
                // jump away.
                let jumps = |body: &[ast::Stmt]| narrow::jumps_away(&self.exhaustive, body);
                let else_jumps = else_body.as_deref().is_some_and(jumps);
                self.narrowed = match (jumps(then_body), else_jumps) {
                    (true, _) => after_else,
                    (false, true) => after_then,
                    (false, false) => narrow::either(&after_then, &after_else),
                };
                typed::StmtKind::If {
                    condition: condition?,
                    then_body: checked_then,
                    else_body: checked_else,
                }
            }
            StmtKind::Loop {
                init,
                condition,
                update,
                body,
            } => {
                // The loop body may run again after any of its assignments.
                let mut in_body = HashSet::new();
                narrow::assigned(body, &mut in_body);

                // A loop variable that only the update changes stays the same for
                // as long as the closures of one round can see it, so they can
                // simply copy it.
                for statement in init {
                    if let ast::StmtKind::Let { id, .. } = &statement.kind
                        && !in_body.contains(id)
                        && !self.assigned_by_closures.contains(id)
                    {
                        self.shared.remove(id);
                    }
                }

                let mut init = self.block(init);
                // A shared loop variable is replaced by a new cell each time
                // around, so it must be `mut`.
                let mut rebind = Vec::new();
                for statement in &mut init {
                    if let typed::StmtKind::Let {
                        name,
                        shared: true,
                        mutable,
                        ..
                    } = &mut statement.kind
                    {
                        *mutable = true;
                        rebind.push(name.clone());
                    }
                }

                let mut in_loop = in_body.clone();
                if let Some(update) = update {
                    narrow::assigned(std::slice::from_ref(&**update), &mut in_loop);
                }
                let entry = narrow::without(&self.narrowed, &in_loop);

                self.narrowed = entry.clone();
                let facts = condition.as_ref().map(|c| self.facts(c));
                let checked_condition = condition.as_ref().map(|c| self.condition(c));
                let (holds, fails) = match facts {
                    Some(facts) => (facts.when_true, facts.when_false),
                    None => Default::default(),
                };

                self.narrowed = narrow::both(&entry, &holds);
                let checked_body = self.block(body);

                // The update follows the body, which may have undone the facts.
                let still_holds = narrow::without(&holds, &in_body);
                self.narrowed = narrow::both(&entry, &still_holds);
                let checked_update = update.as_ref().map(|u| self.statement(u));

                // Without a `break`, the loop ends only when the condition fails.
                self.narrowed = if has_break(body) {
                    entry
                } else {
                    narrow::both(&entry, &fails)
                };
                typed::StmtKind::Loop {
                    rebind,
                    init,
                    condition: match checked_condition {
                        Some(checked) => Some(checked?),
                        None => None,
                    },
                    update: match checked_update {
                        Some(checked) => Some(Box::new(checked?)),
                        None => None,
                    },
                    body: checked_body,
                }
            }
            StmtKind::Block(body) => typed::StmtKind::Block(self.block(body)),
            StmtKind::Switch { id, subject, cases } => self.switch(pos, *id, subject, cases)?,
            StmtKind::Break => typed::StmtKind::Break,
            StmtKind::Continue => typed::StmtKind::Continue,
            StmtKind::Return(_) if self.constructor.is_some() => {
                return self.fail(pos, "`return` is not supported in a constructor");
            }
            StmtKind::Return(value) => {
                typed::StmtKind::Return(self.returned_value(pos, value.as_ref())?)
            }
        };
        Some(typed::Stmt {
            line: pos.line,
            kind,
        })
    }
}
