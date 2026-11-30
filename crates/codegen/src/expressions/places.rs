//! Building the expressions that compound assignments read.

use tsrs_checker::typed::{Expr, ExprKind, Type};

pub(crate) fn variable(name: &str, ty: Type) -> Expr {
    Expr {
        ty,
        kind: ExprKind::Variable(name.to_string()),
    }
}

pub(crate) fn element_at(object: Expr, index: Expr, ty: &Type) -> Expr {
    Expr {
        ty: ty.clone(),
        kind: ExprKind::ElementAt {
            object: Box::new(object),
            index: Box::new(index),
        },
    }
}
