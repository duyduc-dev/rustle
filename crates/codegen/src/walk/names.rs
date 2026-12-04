//! Which names code declares and uses.

use crate::walk::children;
use tsrs_checker::typed::{Expr, ExprKind, ListMethod, Stmt, StmtKind};

/// Does the loop body itself declare a variable with this name?
pub(crate) fn declares(body: &[Stmt], name: &str) -> bool {
    body.iter()
        .any(|statement| matches!(&statement.kind, StmtKind::Let { name: declared, .. } if declared == name))
}

/// Does the loop body declare a variable with a name that the update uses?
pub(crate) fn body_shadows(body: &[Stmt], update: &Stmt) -> bool {
    body.iter().any(|statement| match &statement.kind {
        StmtKind::Let { name, .. } => match &update.kind {
            StmtKind::Assign {
                name: target,
                value,
                ..
            } => target == name || uses_name(value, name),
            StmtKind::AssignElement {
                object,
                index,
                value,
                ..
            } => [object, index, value]
                .into_iter()
                .any(|part| uses_name(part, name)),
            StmtKind::AssignField { object, value, .. }
            | StmtKind::AssignTupleItem { object, value, .. } => {
                uses_name(object, name) || uses_name(value, name)
            }
            StmtKind::Call(call) => uses_name(call, name),
            StmtKind::AssignGlobal { value, .. } => uses_name(value, name),
            StmtKind::StepCounter { name: target, .. } => target == name,
            _ => false,
        },
        _ => false,
    })
}

/// Does the expression mention this variable or function?
pub(crate) fn uses_name(expr: &Expr, name: &str) -> bool {
    let here = match &expr.kind {
        ExprKind::Variable(variable)
        | ExprKind::SharedVariable(variable)
        | ExprKind::Counter(variable) => variable == name,
        ExprKind::FunctionRef(function) => function == name,
        ExprKind::Call { callee, .. } => callee == name,
        ExprKind::Arrow(arrow) => arrow.captures.iter().any(|capture| capture.name == name),
        _ => false,
    };
    here || children(expr)
        .into_iter()
        .any(|child| uses_name(child, name))
}

/// Can evaluating this change something: does it call a function or a method that
/// modifies an array?
pub(crate) fn has_effects(expr: &Expr) -> bool {
    matches!(
        expr.kind,
        ExprKind::Call { .. }
            | ExprKind::MethodCall { .. }
            | ExprKind::New { .. }
            | ExprKind::Push { .. }
            | ExprKind::Pop(_)
            | ExprKind::Shift(_)
            | ExprKind::Unshift { .. }
            | ExprKind::Apply { .. }
            | ExprKind::ArrayCall { .. }
            | ExprKind::CollectionCall { .. }
            | ExprKind::ListCall {
                method: ListMethod::Reverse
                    | ListMethod::Splice
                    | ListMethod::SortDefault
                    | ListMethod::Fill,
                ..
            }
    ) || children(expr).into_iter().any(has_effects)
}
