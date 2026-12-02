//! The statements inside a statement.

use tsrs_checker::typed::{Stmt, StmtKind};

/// This statement and all those inside it, however deep. Statements of arrow
/// functions are not among them.
pub(crate) fn every_statement(statement: &Stmt) -> Vec<&Stmt> {
    let mut found = vec![statement];
    let mut next = 0;
    while let Some(&statement) = found.get(next) {
        next += 1;
        match &statement.kind {
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                found.extend(then_body);
                found.extend(else_body.iter().flatten());
            }
            StmtKind::Loop {
                init, update, body, ..
            } => {
                found.extend(init);
                found.extend(update.as_deref());
                found.extend(body);
            }
            StmtKind::ForOf { body, .. } | StmtKind::Block(body) => found.extend(body),
            StmtKind::Try { body, handler, .. } => {
                found.extend(body);
                found.extend(handler);
            }
            StmtKind::Finally { body, finalizer } => {
                found.extend(body);
                found.extend(finalizer);
            }
            StmtKind::Switch { cases, .. } => {
                found.extend(cases.iter().flat_map(|case| &case.body));
            }
            _ => {}
        }
    }
    found
}
