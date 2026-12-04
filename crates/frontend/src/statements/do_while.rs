//! `do ... while`, written out with the loops there already are.

use crate::ast::Annotation;
use crate::ast::{AssignOp, BinaryOp, BindingId, Expr, ExprKind, Pos, Stmt, StmtKind, Type};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast as js;

/// The variable that is true until the body has run once. Source names may not
/// start with `__`.
const FIRST: &str = "__first";

impl Lowerer {
    /// Without a `continue`, the loop is `for (;;) { body; if (!condition)
    /// break; }`, and the checker follows what the condition proves. A
    /// `continue` must reach the condition, so then it is `while (__first ||
    /// condition)`.
    pub(crate) fn do_while(&mut self, node: &js::DoWhileStatement, pos: Pos) -> Lowered<StmtKind> {
        let body = self.loop_body(&node.body)?;
        // Lowered outside the body, whose variables it cannot see.
        let condition = self.expression(&node.test)?;
        if !continues(&body) {
            let stop = Stmt {
                pos: condition.pos,
                kind: StmtKind::If {
                    condition,
                    then_body: Vec::new(),
                    else_body: Some(vec![Stmt {
                        pos,
                        kind: StmtKind::Break,
                    }]),
                },
            };
            let block = Stmt {
                pos,
                kind: StmtKind::Block(body),
            };
            return Ok(StmtKind::Loop {
                init: Vec::new(),
                condition: None,
                update: None,
                body: vec![block, stop],
                label: None,
            });
        }
        let id = self.next_id;
        self.next_id += 1;
        self.reassigned.insert(id);
        let flag = |value: bool| Expr {
            pos,
            kind: ExprKind::Boolean(value),
        };
        let declare = Stmt {
            pos,
            kind: StmtKind::Let {
                id,
                name: FIRST.to_string(),
                ty: Annotation::Written(Type::Boolean),
                value: flag(true),
            },
        };
        let mut body = body;
        body.insert(0, clear(id, pos, flag(false)));
        let first = Expr {
            pos,
            kind: ExprKind::Variable {
                id,
                name: FIRST.to_string(),
            },
        };
        let condition = Expr {
            pos,
            kind: ExprKind::Binary {
                op: BinaryOp::Or,
                left: Box::new(first),
                right: Box::new(condition),
            },
        };
        let repeat = Stmt {
            pos,
            kind: StmtKind::Loop {
                init: Vec::new(),
                condition: Some(condition),
                update: None,
                body,
                label: None,
            },
        };
        Ok(StmtKind::Block(vec![declare, repeat]))
    }
}

/// `__first = false;`
fn clear(id: BindingId, pos: Pos, value: Expr) -> Stmt {
    Stmt {
        pos,
        kind: StmtKind::Assign {
            id,
            name: FIRST.to_string(),
            op: AssignOp::Set,
            value,
        },
    }
}

/// Does a `continue` in these statements belong to the loop around them?
fn continues(statements: &[Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Continue | StmtKind::ContinueTo(_) => true,
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => continues(then_body) || else_body.as_deref().is_some_and(continues),
        StmtKind::Block(body) => continues(body),
        StmtKind::Try { catch, .. } => continues(&catch.body),
        StmtKind::Switch { cases, .. } => cases.iter().any(|case| continues(&case.body)),
        // An inner loop has its own, but may go on with this one by its label.
        StmtKind::Loop { body, .. } | StmtKind::ForOf { body, .. } => labeled_continue(body),
        _ => false,
    })
}

/// Is there a `continue label` anywhere in these statements?
fn labeled_continue(statements: &[Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::ContinueTo(_) => true,
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => labeled_continue(then_body) || else_body.as_deref().is_some_and(labeled_continue),
        StmtKind::Block(body) | StmtKind::Loop { body, .. } | StmtKind::ForOf { body, .. } => {
            labeled_continue(body)
        }
        StmtKind::Try { body, catch } => labeled_continue(body) || labeled_continue(&catch.body),
        StmtKind::Finally { body, finalizer } => {
            labeled_continue(body) || labeled_continue(finalizer)
        }
        StmtKind::Switch { cases, .. } => cases.iter().any(|case| labeled_continue(&case.body)),
        _ => false,
    })
}
