//! Whether a function keeps values in Wasm memory.

use crate::recursion::Unit;
use crate::walk::children;
use tsrs_checker::typed::{AssignOp, BinaryOp, Expr, ExprKind, Stmt, StmtKind, Type};

/// Might this function keep values in memory while it runs? Strings, arrays and
/// X/// library.
pub(crate) fn uses_memory(unit: &Unit) -> bool {
    let plain = |ty: &Type| matches!(ty, Type::Number | Type::I32 | Type::Boolean | Type::Void);
    if !plain(unit.return_type) || unit.params.iter().any(|p| !plain(&p.ty)) {
        return true;
    }
    let mut pending = Vec::new();
    let divides = expressions(unit.body, &mut pending);
    while let Some(expr) = pending.pop() {
        let helper = matches!(
            expr.kind,
            ExprKind::ToI32(_)
                | ExprKind::Math { .. }
                // Printing lends each value out.
                | ExprKind::Console { .. }
                | ExprKind::Binary {
                    op: BinaryOp::Divide,
                    ..
                }
        ) || matches!(&expr.kind, ExprKind::Binary { op, left, .. }
            if op.is_bitwise() && left.ty == Type::Number);
        if helper || !plain(&expr.ty) {
            return true;
        }
        pending.extend(children(expr));
    }
    divides
}

/// Collects the expressions that statements contain directly. Returns whether
/// any of the statements is a `/=`.
// `'a` is a lifetime: the collected references live as long as the statements.
pub(crate) fn expressions<'a>(statements: &'a [Stmt], found: &mut Vec<&'a Expr>) -> bool {
    let mut divides = false;
    for statement in statements {
        match &statement.kind {
            StmtKind::Let { value, .. } | StmtKind::LetCounter { value, .. } => found.push(value),
            StmtKind::Assign { op, value, .. } => {
                divides |= *op == AssignOp::Divide;
                found.push(value);
            }
            StmtKind::AssignElement {
                object,
                index,
                value,
                ..
            } => found.extend([object, index, value]),
            StmtKind::AssignField { object, value, .. }
            | StmtKind::AssignTupleItem { object, value, .. } => found.extend([object, value]),
            StmtKind::AssignGlobal { value, .. } => found.push(value),
            StmtKind::Construct { fields, .. } => {
                found.extend(fields.iter().map(|(_, value)| value));
            }
            StmtKind::Call(call) => found.push(call),
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => {
                found.push(condition);
                divides |= expressions(then_body, found);
                if let Some(else_body) = else_body {
                    divides |= expressions(else_body, found);
                }
            }
            StmtKind::Loop {
                init,
                condition,
                update,
                body,
                ..
            } => {
                divides |= expressions(init, found);
                found.extend(condition);
                if let Some(update) = update {
                    divides |= expressions(std::slice::from_ref(&**update), found);
                }
                divides |= expressions(body, found);
            }
            StmtKind::ForOf { iterable, body, .. } => {
                found.push(iterable);
                divides |= expressions(body, found);
            }
            StmtKind::Block(body) => divides |= expressions(body, found),
            StmtKind::Switch { subject, cases, .. } => {
                found.push(subject);
                for case in cases {
                    divides |= expressions(&case.body, found);
                }
            }
            StmtKind::Return(value) => found.extend(value),
            StmtKind::Stop { message, .. } => found.push(message),
            StmtKind::Throw(error) => found.push(error),
            StmtKind::Try { body, handler, .. } => {
                divides |= expressions(body, found);
                divides |= expressions(handler, found);
            }
            StmtKind::Finally { body, finalizer } => {
                divides |= expressions(body, found);
                divides |= expressions(finalizer, found);
            }
            StmtKind::StepCounter { .. }
            | StmtKind::Break
            | StmtKind::Continue
            | StmtKind::BreakTo(_)
            | StmtKind::ContinueTo(_) => {}
        }
    }
    divides
}
