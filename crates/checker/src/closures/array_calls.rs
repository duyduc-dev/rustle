//! Array methods with callbacks.

use crate::closures::{context_of, total_is_unwritten, written_total};
use crate::conversions::changeable;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use crate::typed::ArrayMethod as Method;
use tsrs_frontend::ast::Access;
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `map`, `filter` and the other methods that take a callback.
    pub(crate) fn array_call(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        (name, method): (&str, typed::ArrayMethod),
        args: &[ast::Expr],
        wanted: Option<&Type>,
    ) -> Option<typed::Expr> {
        let reduce = matches!(method, Method::Reduce | Method::ReduceRight);
        // `reduce` may leave out the first value: the first item is it.
        let expected_args = if reduce { 2 } else { 1 };
        if args.len() != expected_args && !(reduce && args.len() == 1) {
            if reduce {
                self.argument_range(pos, name, args.len(), 1, 2);
            } else {
                self.wrong_argument_count(pos, name, expected_args, args.len());
            }
            for arg in args {
                self.value(arg, None);
            }
            return None;
        }
        let callback_ast = &args[0];
        // The running total of `reduce` may take its type from the first value,
        // which then is checked before the callback.
        let started = match args.get(1) {
            Some(initial) if total_is_unwritten(callback_ast) => {
                Some(self.starting_total(initial, wanted)?)
            }
            _ => None,
        };
        let total = started.as_ref().map(|started| started.ty.clone());
        // Without a first value, the total is an item.
        let total = match (&total, reduce && args.len() == 1) {
            (None, true) if total_is_unwritten(callback_ast) => Some(element.clone()),
            _ => total,
        };
        let context = context_of(
            method,
            &element,
            total.or_else(|| written_total(callback_ast)),
            wanted,
        );
        let callback = self.callback(callback_ast, context)?;
        // `a.map(() => 0)`: a callback may leave out the parameters it does not use.
        let callback = if reduce {
            callback
        } else {
            with_item_param(callback, &element)
        };
        let Type::Function { params, returns } = callback.ty.clone() else {
            let found = type_name(&callback.ty);
            return self.fail(
                callback_ast.pos,
                format!("`{name}` needs a function, found `{found}`"),
            );
        };
        // `reduce` passes the running total before the item.
        let fixed = if reduce { 2 } else { 1 };
        let with_array = params.len() == fixed + 2;
        if params.len() < fixed || params.len() > fixed + 2 {
            let shape = if reduce {
                "(total, item), (total, item, index) or (total, item, index, array)"
            } else {
                "(item), (item, index) or (item, index, array)"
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
        if with_array {
            let whole_array =
                matches!(&params[fixed + 1], Type::Array(inner, _) if **inner == element);
            if !whole_array {
                return self.fail(
                    callback_ast.pos,
                    format!(
                        "the last parameter of the callback of `{name}` is the array, not `{}`",
                        type_name(&params[fixed + 1])
                    ),
                );
            }
            if !matches!(callback.kind, typed::ExprKind::Arrow(_)) {
                return self.fail(
                    callback_ast.pos,
                    "to use the array in a callback, write the callback as an arrow function",
                );
            }
        }
        let returns = *returns;
        let (needs, ty) = callback_result(method, &element, &params[0], &returns);
        if let Some(needs) = needs {
            return self.fail(
                callback_ast.pos,
                format!("the callback of `{name}` must return {needs}"),
            );
        }
        let initial = match (started, args.get(1)) {
            (Some(started), _) => Some(Box::new(started)),
            (None, Some(initial)) => Some(Box::new(self.expect(initial, &returns)?)),
            (None, None) => None,
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::ArrayCall {
                object: Box::new(object),
                method,
                callback: Box::new(callback),
                index,
                initial,
                with_array,
            },
        })
    }
}

/// What the callback must return instead, if what it returns will not do, and
/// what the whole call gives. `first` is the callback's first parameter.
fn callback_result(
    method: Method,
    element: &Type,
    first: &Type,
    returns: &Type,
) -> (Option<String>, Type) {
    let boolean = || (*returns != Type::Boolean).then(|| "a `boolean`".to_string());
    match method {
        Method::Map if *returns == Type::Void => (Some("a value".to_string()), Type::Void),
        Method::Map if returns.is_undefinable() => (
            Some("a value: an array cannot hold `undefined` yet".to_string()),
            Type::Void,
        ),
        Method::Map => (None, Type::Array(Box::new(returns.clone()), Access::Full)),
        Method::ForEach => (None, Type::Void),
        Method::Filter => (
            boolean(),
            Type::Array(Box::new(element.clone()), Access::Full),
        ),
        Method::Some | Method::Every => (boolean(), Type::Boolean),
        Method::FindIndex | Method::FindLastIndex => (boolean(), Type::I32),
        // Where the items may be `null`, so may the result: see `is_ambiguous`.
        Method::Find | Method::FindLast => match element {
            Type::Nullable(..) => (boolean(), element.clone()),
            _ => (
                boolean(),
                Type::Nullable(Box::new(element.clone()), Nothing::Undefined),
            ),
        },
        Method::FlatMap => match returns {
            Type::Array(..) => (None, changeable(returns)),
            _ => (
                Some("an array: for one value each, use `map`".to_string()),
                Type::Void,
            ),
        },
        Method::Reduce | Method::ReduceRight => {
            // The first parameter is the running total.
            let needs = (returns != first)
                .then(|| format!("`{}`, like its first parameter", type_name(first)));
            (needs, returns.clone())
        }
        Method::Sort | Method::EachEntry => unreachable!("these are checked by themselves"),
    }
}

/// An arrow function with no parameters, given an unused one for the item, so that it
/// is called like any other callback.
fn with_item_param(mut callback: typed::Expr, element: &Type) -> typed::Expr {
    if let typed::ExprKind::Arrow(arrow) = &mut callback.kind
        && arrow.params.is_empty()
        && let Type::Function { params, .. } = &mut callback.ty
    {
        arrow.params.push(typed::Param {
            name: "__item".to_string(),
            ty: element.clone(),
            mutable: false,
            shared: false,
            default: None,
        });
        params.push(element.clone());
    }
    callback
}
