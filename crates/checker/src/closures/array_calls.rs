//! Array methods with callbacks.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use crate::typed::ArrayMethod as Method;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `map`, `filter` and the other methods that take a callback.
    pub(crate) fn array_call(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        name: &str,
        method: typed::ArrayMethod,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let reduce = method == Method::Reduce;
        let expected_args = if reduce { 2 } else { 1 };
        if args.len() != expected_args {
            self.wrong_argument_count(pos, name, expected_args, args.len());
            for arg in args {
                self.value(arg, None);
            }
            return None;
        }
        let callback_ast = &args[0];
        let callback = self.value(callback_ast, None)?;
        let Type::Function { params, returns } = callback.ty.clone() else {
            let found = type_name(&callback.ty);
            return self.fail(
                callback_ast.pos,
                format!("`{name}` needs a function, found `{found}`"),
            );
        };
        // `reduce` passes the running total before the item.
        let fixed = if reduce { 2 } else { 1 };
        if params.len() != fixed && params.len() != fixed + 1 {
            let shape = if reduce {
                "(total, item) or (total, item, index)"
            } else {
                "(item) or (item, index)"
            };
            return self.fail(
                callback_ast.pos,
                format!("the callback of `{name}` should take {shape}"),
            );
        }
        let item = &params[fixed - 1];
        if *item != element {
            return self.fail(
                callback_ast.pos,
                format!(
                    "the callback of `{name}` takes `{}`, but the items are `{}`",
                    type_name(item),
                    type_name(&element)
                ),
            );
        }
        let index = params.get(fixed).cloned();
        if let Some(index) = &index
            && !matches!(index, Type::I32 | Type::Number)
        {
            return self.fail(
                callback_ast.pos,
                format!(
                    "the index of a callback is a number, not `{}`",
                    type_name(index)
                ),
            );
        }
        let returns = *returns;
        // What the callback must return, if it may not return anything, and what
        // the whole call gives.
        let (needs, ty) = match method {
            Method::Map if returns == Type::Void => (Some("a value".to_string()), Type::Void),
            Method::Map => (None, Type::Array(Box::new(returns.clone()))),
            Method::ForEach => (None, Type::Void),
            Method::Filter | Method::Some | Method::Every | Method::FindIndex => {
                let needs = (returns != Type::Boolean).then(|| "a `boolean`".to_string());
                let ty = match method {
                    Method::Filter => Type::Array(Box::new(element.clone())),
                    Method::FindIndex => Type::I32,
                    _ => Type::Boolean,
                };
                (needs, ty)
            }
            Method::Reduce => {
                let total = &params[0];
                let needs = (returns != *total)
                    .then(|| format!("`{}`, like its first parameter", type_name(total)));
                (needs, returns.clone())
            }
        };
        if let Some(needs) = needs {
            return self.fail(
                callback_ast.pos,
                format!("the callback of `{name}` must return {needs}"),
            );
        }
        let initial = match args.get(1) {
            Some(initial) => Some(Box::new(self.expect(initial, &returns)?)),
            None => None,
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::ArrayCall {
                object: Box::new(object),
                method,
                callback: Box::new(callback),
                index,
                initial,
            },
        })
    }
}
