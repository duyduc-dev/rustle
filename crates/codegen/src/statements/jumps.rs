//! Where `break` and `continue` are, which decides how loops are written.

use tsrs_checker::typed::{Stmt, StmtKind};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Jump {
    Break,
    Continue,
}

/// Does `body` contain this jump, aimed at the loop that owns `body`?
pub(crate) fn contains_jump(body: &[Stmt], jump: Jump) -> bool {
    body.iter().any(|statement| match &statement.kind {
        StmtKind::Break => jump == Jump::Break,
        StmtKind::Continue => jump == Jump::Continue,
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            contains_jump(then_body, jump)
                || else_body
                    .as_deref()
                    .is_some_and(|body| contains_jump(body, jump))
        }
        StmtKind::Block(body) => contains_jump(body, jump),
        StmtKind::Try { handler, .. } => contains_jump(handler, jump),
        // A `break` in a `switch` leaves only that, but `continue` goes on to
        // the loop.
        StmtKind::Switch { cases, .. } => {
            jump == Jump::Continue && cases.iter().any(|case| contains_jump(&case.body, jump))
        }
        // Jumps inside a nested loop belong to that loop.
        _ => false,
    })
}

/// Is there a `continue` for this loop inside a `switch`?
pub(crate) fn continues_in_switch(body: &[Stmt]) -> bool {
    body.iter().any(|statement| match &statement.kind {
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            continues_in_switch(then_body) || else_body.as_deref().is_some_and(continues_in_switch)
        }
        StmtKind::Block(body) => continues_in_switch(body),
        StmtKind::Try { handler, .. } => continues_in_switch(handler),
        StmtKind::Switch { cases, .. } => cases
            .iter()
            .any(|case| contains_jump(&case.body, Jump::Continue)),
        _ => false,
    })
}

/// Is there a `break label` or `continue label` for this loop anywhere in `body`,
/// however deep?
pub(crate) fn jumps_to(body: &[Stmt], label: &str, jump: Jump) -> bool {
    body.iter().any(|statement| match &statement.kind {
        StmtKind::BreakTo(found) => jump == Jump::Break && found == label,
        StmtKind::ContinueTo(found) => jump == Jump::Continue && found == label,
        StmtKind::Block(body) | StmtKind::Loop { body, .. } | StmtKind::ForOf { body, .. } => {
            jumps_to(body, label, jump)
        }
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            jumps_to(then_body, label, jump)
                || else_body
                    .as_deref()
                    .is_some_and(|body| jumps_to(body, label, jump))
        }
        StmtKind::Try { body, handler, .. } => {
            jumps_to(body, label, jump) || jumps_to(handler, label, jump)
        }
        StmtKind::Finally { body, finalizer } => {
            jumps_to(body, label, jump) || jumps_to(finalizer, label, jump)
        }
        StmtKind::Switch { cases, .. } => {
            cases.iter().any(|case| jumps_to(&case.body, label, jump))
        }
        _ => false,
    })
}
