//! `for` counters that can only hold whole numbers. They are kept as integers,
//! which is much faster where they index an array.

use crate::state::Checker;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, AssignOp, BindingId, ExprKind, StmtKind, Type};

/// The largest step. Counting from an `i32` in steps no larger than this, a
/// counter would need trillions of rounds to pass 2^53, from where on a
/// `number` is no longer exact and would differ from the integer.
const LARGEST_STEP: f64 = 1024.0;

impl Checker {
    /// The loop variable that `update` moves by a whole step, and that step, if
    /// nothing else assigns the variable. Arrow functions may read it: each
    /// gets a copy, as for any variable that only the update changes.
    pub(crate) fn counter_step(
        &self,
        init: &[ast::Stmt],
        update: Option<&ast::Stmt>,
        in_body: &HashSet<BindingId>,
    ) -> Option<(BindingId, i32)> {
        let [declaration] = init else {
            return None;
        };
        let StmtKind::Let { id, .. } = &declaration.kind else {
            return None;
        };
        let StmtKind::Assign {
            id: target,
            op,
            value,
            ..
        } = &update?.kind
        else {
            return None;
        };
        let ExprKind::Number(step) = value.kind else {
            return None;
        };
        let whole = step.fract() == 0.0 && (1.0..=LARGEST_STEP).contains(&step);
        let elsewhere = in_body.contains(id) || self.assigned_by_closures.contains(id);
        if target != id || !whole || elsewhere {
            return None;
        }
        match op {
            AssignOp::Add => Some((*id, step as i32)),
            AssignOp::Subtract => Some((*id, -(step as i32))),
            _ => None,
        }
    }

    /// Makes the declared variable a counter, if it is a `number` that starts as
    /// a whole one. Returns its name.
    pub(crate) fn declare_counter(
        &mut self,
        id: BindingId,
        init: &mut [typed::Stmt],
    ) -> Option<String> {
        let [declaration] = init else {
            return None;
        };
        let typed::StmtKind::Let {
            name,
            ty: Type::Number,
            value,
            ..
        } = &declaration.kind
        else {
            return None;
        };
        if !value.is_whole() {
            return None;
        }
        let (name, value) = (name.clone(), value.clone());
        declaration.kind = typed::StmtKind::LetCounter {
            name: name.clone(),
            value,
        };
        self.counters.insert(id);
        Some(name)
    }
}
