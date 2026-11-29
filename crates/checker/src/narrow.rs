//! Narrowing: knowing that a `T | null` variable is not null at a given point.
//!
//! The checker keeps the set of such variables as it walks a function. A null
//! check adds to it, and so does assigning a value. The set must never claim too
//! much: generated code relies on it.
//!
//! Only variables and parameters are narrowed. A property could be set back to
//! `null` through another handle or by any function call.

use std::collections::HashSet;

use tsrs_frontend::ast::{self, BinaryOp, BindingId, ExprKind, StmtKind, Type, UnaryOp};

use crate::{Checker, has_break, is_endless};

pub(crate) type Narrowed = HashSet<BindingId>;

/// What a condition proves about variables: when it is true, and when it is false.
pub(crate) struct Facts {
    pub when_true: Narrowed,
    pub when_false: Narrowed,
}

impl Facts {
    fn nothing() -> Facts {
        Facts {
            when_true: Narrowed::new(),
            when_false: Narrowed::new(),
        }
    }
}

impl Checker {
    pub(crate) fn facts(&self, condition: &ast::Expr) -> Facts {
        match &condition.kind {
            ExprKind::Binary {
                op: op @ (BinaryOp::Equal | BinaryOp::NotEqual),
                left,
                right,
            } => {
                // `x !== null`, or the other way around.
                let variable = match (&left.kind, &right.kind) {
                    (ExprKind::Variable { id, .. }, ExprKind::Null)
                    | (ExprKind::Null, ExprKind::Variable { id, .. }) => *id,
                    _ => return Facts::nothing(),
                };
                if !matches!(self.variables.get(&variable), Some(Type::Nullable(_)))
                    || self.assigned_by_closures.contains(&variable)
                {
                    return Facts::nothing();
                }
                let proved = Narrowed::from([variable]);
                let mut facts = Facts::nothing();
                if *op == BinaryOp::NotEqual {
                    facts.when_true = proved;
                } else {
                    facts.when_false = proved;
                }
                facts
            }
            ExprKind::Unary {
                op: UnaryOp::Not,
                operand,
            } => {
                let facts = self.facts(operand);
                Facts {
                    when_true: facts.when_false,
                    when_false: facts.when_true,
                }
            }
            ExprKind::Binary {
                op: BinaryOp::And,
                left,
                right,
            } => {
                let (a, b) = (self.facts(left), self.facts(right));
                // False because `a` was false, or `a` true and `b` false.
                let right_failed = &a.when_true | &b.when_false;
                Facts {
                    when_false: &a.when_false & &right_failed,
                    when_true: &a.when_true | &b.when_true,
                }
            }
            ExprKind::Binary {
                op: BinaryOp::Or,
                left,
                right,
            } => {
                let (a, b) = (self.facts(left), self.facts(right));
                // True because `a` was true, or `a` false and `b` true.
                let right_passed = &a.when_false | &b.when_true;
                Facts {
                    when_true: &a.when_true & &right_passed,
                    when_false: &a.when_false | &b.when_false,
                }
            }
            _ => Facts::nothing(),
        }
    }

    /// Is this a variable that is currently known not to be null?
    pub(crate) fn is_narrowed_variable(&self, expr: &ast::Expr) -> bool {
        matches!(&expr.kind, ExprKind::Variable { id, .. } if self.narrowed.contains(id))
    }
}

/// Every variable assigned anywhere in these statements.
pub(crate) fn assigned(statements: &[ast::Stmt], found: &mut Narrowed) {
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
            _ => {}
        }
    }
}

/// Do these statements always jump away, so that the code after them is not
/// reached from here?
pub(crate) fn jumps_away(statements: &[ast::Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Return(_) | StmtKind::Break | StmtKind::Continue => true,
        StmtKind::Block(body) => jumps_away(body),
        StmtKind::If {
            then_body,
            else_body: Some(else_body),
            ..
        } => jumps_away(then_body) && jumps_away(else_body),
        StmtKind::Loop {
            condition, body, ..
        } => is_endless(condition.as_ref()) && !has_break(body),
        _ => false,
    })
}
