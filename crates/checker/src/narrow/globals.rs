//! Top-level variables in narrowing. A check narrows one only until something
//! that runs the program's own code could change it: a call of a function,
//! method or callback, a `new`, a loop's next turn, or a closure running later.

use crate::narrow::Narrowed;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BindingId, ExprKind, Type};

/// Ids from the top down stand for globals, which have none in the source.
pub(crate) fn is_global_id(id: BindingId) -> bool {
    id > usize::MAX / 2
}

impl Checker {
    /// Gives a top-level variable its type, and an id to narrow it by.
    pub(crate) fn declare_global(&mut self, name: &str, ty: Type) {
        let next = usize::MAX - self.global_ids.len();
        let id = *self.global_ids.entry(name.to_string()).or_insert(next);
        self.variables.insert(id, ty.clone());
        self.globals.insert(name.to_string(), ty);
    }

    /// Puts the top-level variables back among `variables`, after they were
    /// reset for a new function.
    pub(crate) fn add_global_variables(&mut self) {
        for (name, id) in &self.global_ids {
            if let Some(ty) = self.globals.get(name) {
                self.variables.insert(*id, ty.clone());
            }
        }
    }

    /// The id a check narrows by: a variable's, or a global's.
    pub(crate) fn narrowing_id(&self, expr: &ast::Expr) -> Option<BindingId> {
        match &expr.kind {
            ExprKind::Variable { id, .. } => Some(*id),
            ExprKind::Global(name) => self.global_ids.get(name).copied(),
            _ => None,
        }
    }

    /// What is known about every global is no longer so.
    pub(crate) fn forget_globals(&mut self) {
        self.narrowed.retain(|id, _| !is_global_id(*id));
    }

    /// Call after checking an expression: if it runs the program's code, no check
    /// of a global before it holds any more.
    pub(crate) fn note_code_ran(&mut self, checked: &typed::Expr) {
        if may_run_code_typed(&checked.kind) {
            self.forget_globals();
        }
    }
}

/// Does this checked expression call code of the program? Its parts have been
/// seen on their own already.
fn may_run_code_typed(kind: &typed::ExprKind) -> bool {
    use typed::ExprKind::*;
    matches!(
        kind,
        Call { .. }
            | Apply { .. }
            | MethodCall { .. }
            | ArrayCall { .. }
            | Dom { .. }
            | New { .. }
            | Optional { .. }
    )
}

/// Could evaluating this expression run the program's code? Only the plain
/// kinds are known not to; anything else counts as running it.
pub(crate) fn may_run_code(expr: &ast::Expr) -> bool {
    let any = |list: &[ast::Expr]| list.iter().any(may_run_code);
    match &expr.kind {
        ExprKind::Number(_)
        | ExprKind::Boolean(_)
        | ExprKind::String(_)
        | ExprKind::Null
        | ExprKind::Undefined
        | ExprKind::NullOrUndefined
        | ExprKind::Variable { .. }
        | ExprKind::Global(_)
        | ExprKind::This
        | ExprKind::FunctionValue(_)
        | ExprKind::EnumMember { .. }
        | ExprKind::Arrow(_) => false,
        ExprKind::EnumName { index, .. } => may_run_code(index),
        ExprKind::Unary { operand, .. } => may_run_code(operand),
        ExprKind::Binary { left, right, .. } | ExprKind::Coalesce { left, right } => {
            may_run_code(left) || may_run_code(right)
        }
        ExprKind::Member { object, .. } => may_run_code(object),
        ExprKind::Index { object, index } => may_run_code(object) || may_run_code(index),
        ExprKind::Present(value) | ExprKind::Spread(value) => may_run_code(value),
        ExprKind::TypeofIs { value, .. } => may_run_code(value),
        ExprKind::Conditional {
            condition,
            then_value,
            else_value,
        } => may_run_code(condition) || may_run_code(then_value) || may_run_code(else_value),
        ExprKind::Template { values, .. } => any(values),
        ExprKind::Array(elements) => any(elements),
        ExprKind::Math { args, .. } | ExprKind::NumberOp { args, .. } => any(args),
        _ => true,
    }
}

/// What is known without what is known about globals.
pub(crate) fn drop_globals(known: &Narrowed) -> Narrowed {
    known
        .iter()
        .filter(|(id, _)| !is_global_id(**id))
        .map(|(id, kinds)| (*id, kinds.clone()))
        .collect()
}
