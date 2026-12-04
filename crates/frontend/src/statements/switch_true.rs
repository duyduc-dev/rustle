//! `switch (true)`: each `case` holds a condition, and the first that is true runs.

use crate::ast::{Expr, Pos, Stmt, StmtKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};
use std::collections::HashMap;

impl Lowerer {
    /// Is this `switch (true)`?
    pub(crate) fn is_switch_true(node: &js::SwitchStatement) -> bool {
        matches!(
            node.discriminant.without_parentheses(),
            Expression::BooleanLiteral(literal) if literal.value
        )
    }

    /// The same as `if (case1) { ... } else if (case2) { ... } else { default }`.
    /// Each body must end by leaving the `switch` (`break`, `return`, `continue`,
    /// `throw`), which is what makes the chain the same: nothing falls through.
    pub(crate) fn switch_true(&mut self, node: &js::SwitchStatement) -> Lowered<StmtKind> {
        let mut branches: Vec<(Option<Expr>, Vec<Stmt>, Pos)> = Vec::new();
        let last = node.cases.len().saturating_sub(1);
        for (index, case) in node.cases.iter().enumerate() {
            if case.consequent.is_empty() && index != last {
                let message = "cases that share a body are not supported in `switch (true)`: \
                               join the conditions with `||`";
                return Err(self.error(case.span, message));
            }
            if case.test.is_none() && index != last {
                return Err(self.error(case.span, "`default` must come last"));
            }
            let condition = match &case.test {
                Some(test) => Some(self.expression(test)?),
                None => None,
            };
            self.scopes.push(HashMap::new());
            // A `break` leaves the `switch`, as it does in an ordinary one.
            self.switch_depth += 1;
            let body = self.statements(&case.consequent);
            self.switch_depth -= 1;
            self.scopes.pop();
            let mut body = body?;
            let leaves = ends_by_leaving(&body);
            if !leaves && index != last {
                let message = "each `case` of a `switch` must end with `break`, `return`, \
                               `continue` or `throw`";
                return Err(self.error(case.span, message));
            }
            drop_final_break(&mut body);
            if stray_break(&body).is_some() {
                let message = "`break` can only end a `case` of `switch (true)`";
                return Err(self.error(node.span, message));
            }
            branches.push((condition, body, self.position(case.span)));
        }
        if branches.is_empty() {
            return Err(self.error(node.span, "this `switch` has no cases"));
        }
        // Built from the last case back: each `if` has the ones after it as its `else`.
        let mut tail: Option<Vec<Stmt>> = None;
        for (condition, body, pos) in branches.into_iter().rev() {
            tail = Some(match condition {
                Some(condition) => vec![Stmt {
                    pos,
                    kind: StmtKind::If {
                        condition,
                        then_body: body,
                        else_body: tail.take(),
                    },
                }],
                // `default` is last, so nothing is after it.
                None => body,
            });
        }
        Ok(StmtKind::Block(tail.unwrap_or_default()))
    }
}

/// A `break` that is not the last statement, outside any loop or `switch`
/// inside it: it would leave the `switch`, which is no longer there.
fn stray_break(body: &[Stmt]) -> Option<&Stmt> {
    for stmt in body {
        match &stmt.kind {
            StmtKind::Break => return Some(stmt),
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                if let Some(found) = stray_break(then_body) {
                    return Some(found);
                }
                if let Some(found) = else_body.as_deref().and_then(stray_break) {
                    return Some(found);
                }
            }
            StmtKind::Block(inner) => {
                if let Some(found) = stray_break(inner) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

/// Does this body end with a statement that leaves it, however it is wrapped in braces?
fn ends_by_leaving(body: &[Stmt]) -> bool {
    match body.last().map(|stmt| &stmt.kind) {
        Some(
            StmtKind::Break
            | StmtKind::Return(_)
            | StmtKind::Continue
            | StmtKind::BreakTo(_)
            | StmtKind::ContinueTo(_)
            | StmtKind::Throw(_),
        ) => true,
        Some(StmtKind::Block(inner)) => ends_by_leaving(inner),
        _ => false,
    }
}

/// Takes off the `break` that ends a body, even inside braces.
fn drop_final_break(body: &mut Vec<Stmt>) {
    match body.last_mut().map(|stmt| &mut stmt.kind) {
        Some(StmtKind::Break) => {
            body.pop();
        }
        Some(StmtKind::Block(inner)) => drop_final_break(inner),
        _ => {}
    }
}
