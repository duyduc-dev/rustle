//! Assignments and jumps.

use crate::narrow::Kind;
use crate::narrow::can_narrow;
use crate::narrow::kinds_of;
use crate::state::Checker;
use crate::statements::has_break;
use crate::statements::is_endless;
use crate::statements::leaves;
use crate::switch::switch_returns;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, BindingId, StmtKind};

/// Every variable assigned anywhere in these statements.
pub(crate) fn assigned(statements: &[ast::Stmt], found: &mut HashSet<BindingId>) {
    for statement in statements {
        match &statement.kind {
            StmtKind::Assign { id, .. } => {
                found.insert(*id);
            }
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                assigned(then_body, found);
                if let Some(else_body) = else_body {
                    assigned(else_body, found);
                }
            }
            StmtKind::Loop {
                init, update, body, ..
            } => {
                assigned(init, found);
                assigned(body, found);
                if let Some(update) = update {
                    assigned(std::slice::from_ref(&**update), found);
                }
            }
            StmtKind::ForOf { body, .. } | StmtKind::Block(body) => assigned(body, found),
            StmtKind::Try { body, catch } => {
                assigned(body, found);
                assigned(&catch.body, found);
            }
            StmtKind::Finally { body, finalizer } => {
                assigned(body, found);
                assigned(finalizer, found);
            }
            StmtKind::Switch { cases, .. } => {
                for case in cases {
                    assigned(&case.body, found);
                }
            }
            _ => {}
        }
    }
}

/// Do these statements always jump away, so that the code after them is not
/// reached from here? `exhaustive` lists the `switch` statements known to always
/// match a case.
pub(crate) fn jumps_away(exhaustive: &HashSet<usize>, statements: &[ast::Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Return(_)
        | StmtKind::Stop { .. }
        | StmtKind::Throw(_)
        | StmtKind::Break
        | StmtKind::Continue
        | StmtKind::BreakTo(_)
        | StmtKind::ContinueTo(_) => true,
        StmtKind::Call(_) => exhaustive.contains(&crate::statements::diverging_key(statement.pos)),
        StmtKind::Block(body) => jumps_away(exhaustive, body),
        StmtKind::Try { body, catch } => {
            jumps_away(exhaustive, body) && jumps_away(exhaustive, &catch.body)
        }
        StmtKind::Finally { body, finalizer } => {
            jumps_away(exhaustive, body) || jumps_away(exhaustive, finalizer)
        }
        StmtKind::If {
            then_body,
            else_body: Some(else_body),
            ..
        } => jumps_away(exhaustive, then_body) && jumps_away(exhaustive, else_body),
        StmtKind::Loop {
            condition,
            body,
            label,
            ..
        } => is_endless(condition.as_ref()) && !leaves(body, label.as_deref()),
        // A `break` here only leaves the `switch`.
        StmtKind::Switch { id, cases, .. } => {
            switch_returns(exhaustive, *id, cases)
                || exhaustive.contains(id)
                    && cases
                        .iter()
                        .all(|case| jumps_away(exhaustive, &case.body) && !has_break(&case.body))
        }
        _ => false,
    })
}

impl Checker {
    /// After `x = value`, records what `x` can now hold.
    pub(crate) fn note_assigned(
        &mut self,
        id: BindingId,
        value: &ast::Expr,
        checked: Option<&typed::Expr>,
    ) {
        let declared = &self.variables[&id];
        if !can_narrow(declared) || self.assigned_by_closures.contains(&id) {
            return;
        }
        // If the value was rejected, assume it was not `null`, to avoid more
        // errors.
        let kinds = match checked {
            Some(checked) => self.kinds_given(value, checked),
            None => {
                let mut kinds = kinds_of(declared);
                kinds.remove(&Kind::Null);
                kinds.remove(&Kind::Undefined);
                kinds
            }
        };
        self.narrowed.insert(id, kinds);
    }
}
