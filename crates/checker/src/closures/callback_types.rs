//! What a callback of an array method is given, where it writes no types.

use crate::closures::Context;
use crate::conversions::without_null;
use crate::state::Checker;
use crate::typed;
use crate::typed::ArrayMethod as Method;
use tsrs_frontend::ast::{self, Access, Type};

/// What a callback that writes no types is given, and what it must return.
pub(crate) fn context_of(
    method: Method,
    element: &Type,
    total: Option<Type>,
    wanted: Option<&Type>,
) -> Context {
    let item = element.clone();
    // As for a variable, a position that writes no type is a `number`. The
    // array itself comes last.
    let whole = Type::Array(Box::new(element.clone()), Access::Full);
    let mut params = vec![item, Type::Number, whole];
    let wanted_array = match wanted.map(without_null) {
        Some(Type::Array(item, _)) => Some(item),
        _ => None,
    };
    let returns = match method {
        Method::Map => wanted_array.map(|item| (**item).clone()),
        Method::FlatMap => wanted_array.map(|item| Type::Array(item.clone(), Access::ReadOnly)),
        Method::ForEach => Some(Type::Void),
        Method::Reduce | Method::ReduceRight => {
            params.splice(0..0, total.clone());
            total
        }
        _ => Some(Type::Boolean),
    };
    Context { params, returns }
}

/// Is this an arrow function whose first parameter writes no type?
pub(crate) fn total_is_unwritten(callback: &ast::Expr) -> bool {
    matches!(&callback.kind, ast::ExprKind::Arrow(arrow)
        if arrow.params.first().is_some_and(|param| arrow.untyped.contains(&param.id)))
}

/// The type an arrow function writes for its first parameter.
pub(crate) fn written_total(callback: &ast::Expr) -> Option<Type> {
    let ast::ExprKind::Arrow(arrow) = &callback.kind else {
        return None;
    };
    let first = arrow.params.first()?;
    (!arrow.untyped.contains(&first.id)).then(|| first.ty.clone())
}

impl Checker {
    /// The first value of a running total whose type is not written: of the type
    /// the result is wanted as, or its own, as for a variable.
    pub(crate) fn starting_total(
        &mut self,
        initial: &ast::Expr,
        wanted: Option<&Type>,
    ) -> Option<typed::Expr> {
        match wanted {
            Some(wanted) => self.expect(initial, wanted),
            None => self.inferred(initial, false),
        }
    }
}
