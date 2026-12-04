//! `return`, and whether every path returns.

use crate::state::Checker;
use crate::switch;
use crate::type_name::type_name;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, ExprKind, Pos, StmtKind, Type};

/// Does every path through these statements end in `return` or `throw` (or never
/// end)?
///
/// This must not be more generous than `rustc`, or accepted code would fail to
/// compile.
pub(crate) fn always_returns_in(exhaustive: &HashSet<usize>, statements: &[ast::Stmt]) -> bool {
    let returns = |body: &[ast::Stmt]| always_returns_in(exhaustive, body);
    statements.iter().any(|statement| match &statement.kind {
        // After `throw` nothing runs either.
        StmtKind::Return(_) | StmtKind::Stop { .. } | StmtKind::Throw(_) => true,
        StmtKind::Call(_) => exhaustive.contains(&diverging_key(statement.pos)),
        StmtKind::Block(body) => returns(body),
        StmtKind::Try { body, catch } => diverges(body) && returns(&catch.body),
        StmtKind::Finally { body, finalizer } => diverges(body) || returns(finalizer),
        StmtKind::If {
            then_body,
            else_body: Some(else_body),
            ..
        } => returns(then_body) && returns(else_body),
        StmtKind::Loop {
            condition,
            body,
            label,
            ..
        } => is_endless(condition.as_ref()) && !leaves(body, label.as_deref()),
        StmtKind::Switch { id, cases, .. } => switch::switch_returns(exhaustive, *id, cases),
        _ => false,
    })
}

/// What the set of switch ids also holds: where a call of a function that never
/// returns stands. The ids are small counters, so a key that is near the top of the
/// range cannot be one.
pub(crate) fn diverging_key(pos: Pos) -> usize {
    usize::MAX - (pos.line << 16) - pos.column
}

/// Does this code never reach its end? Narrower than `always_returns_in`: it is
/// what the code generator can see, and it needs it to write a `try`.
fn diverges(statements: &[ast::Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Return(_) | StmtKind::Stop { .. } | StmtKind::Throw(_) => true,
        StmtKind::Block(body) => diverges(body),
        StmtKind::If {
            then_body,
            else_body: Some(else_body),
            ..
        } => diverges(then_body) && diverges(else_body),
        StmtKind::Try { body, catch } => diverges(body) && diverges(&catch.body),
        StmtKind::Finally { body, finalizer } => diverges(body) || diverges(finalizer),
        _ => false,
    })
}

/// `while (true)` and `for (;;)` only end through `break` or `return`.
pub(crate) fn is_endless(condition: Option<&ast::Expr>) -> bool {
    condition.is_none_or(|c| matches!(c.kind, ExprKind::Boolean(true)))
}

/// Is there a way out of a loop with this body, other than `return`: a `break`, or a
/// `break label` that names the loop, from however deep?
pub(crate) fn leaves(body: &[ast::Stmt], label: Option<&str>) -> bool {
    has_break(body) || label.is_some_and(|label| breaks_to(body, label))
}

/// Is there a `break label` anywhere in these statements?
fn breaks_to(statements: &[ast::Stmt], label: &str) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::BreakTo(found) => found == label,
        StmtKind::Block(body) | StmtKind::Loop { body, .. } | StmtKind::ForOf { body, .. } => {
            breaks_to(body, label)
        }
        StmtKind::Try { body, catch } => breaks_to(body, label) || breaks_to(&catch.body, label),
        StmtKind::Finally { body, finalizer } => {
            breaks_to(body, label) || breaks_to(finalizer, label)
        }
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            breaks_to(then_body, label) || else_body.as_deref().is_some_and(|b| breaks_to(b, label))
        }
        StmtKind::Switch { cases, .. } => cases.iter().any(|case| breaks_to(&case.body, label)),
        _ => false,
    })
}

/// Is there a `break` that leaves the loop owning these statements?
pub(crate) fn has_break(statements: &[ast::Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Break => true,
        StmtKind::Block(body) => has_break(body),
        StmtKind::Try { catch, .. } => has_break(&catch.body),
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => has_break(then_body) || else_body.as_deref().is_some_and(has_break),
        // A `break` in a nested loop leaves that loop.
        _ => false,
    })
}

impl Checker {
    /// `Option<Option<..>>`: the outer `None` means an error was reported, the
    /// inner one is a plain `return;`.
    pub(crate) fn returned_value(
        &mut self,
        pos: Pos,
        value: Option<&ast::Expr>,
    ) -> Option<Option<typed::Expr>> {
        if self.inferring {
            return self.first_return(value);
        }
        let expected = self.return_type.clone();
        if expected == Type::Never {
            let message = format!(
                "{} never returns, so it cannot `return`",
                self.function_name
            );
            return self.fail(pos, message);
        }
        match value {
            None if expected == Type::Void => Some(None),
            None => self.fail(
                pos,
                format!("`return` needs a value of type `{}`", type_name(&expected)),
            ),
            Some(value) if expected == Type::Void => {
                // `return log();` is fine when `log` returns nothing either.
                if let ExprKind::Call { .. }
                | ExprKind::GenericCall { .. }
                | ExprKind::MethodCall { .. }
                | ExprKind::GenericMethodCall { .. }
                | ExprKind::Apply { .. }
                | ExprKind::Document { .. }
                | ExprKind::Console { .. }
                | ExprKind::Optional { .. } = value.kind
                {
                    let call = self.call_statement(value)?;
                    if call.ty == Type::Void {
                        return Some(Some(call));
                    }
                }
                let message = format!(
                    "{} returns `void`, so `return` cannot have a value",
                    self.function_name
                );
                self.fail(value.pos, message)
            }
            Some(value) => Some(Some(self.expect(value, &expected)?)),
        }
    }
}
