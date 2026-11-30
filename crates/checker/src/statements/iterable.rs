//! What `for ... of` goes through.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Type};

impl Checker {
    /// The value after `of`, and the type of each item: of an array, a set, or
    /// the keys or values of a map.
    pub(crate) fn walked(&mut self, expr: &ast::Expr) -> Option<(typed::Expr, Type)> {
        if let ExprKind::MethodCall {
            object,
            method,
            args,
        } = &expr.kind
            && matches!(method.as_str(), "keys" | "values")
            && args.is_empty()
        {
            let owner = self.value(object, None)?;
            if matches!(owner.ty, Type::Map(..)) {
                let view = self.map_view(owner, method == "keys");
                let Type::Array(item) = view.ty.clone() else {
                    unreachable!("a view is typed as a list");
                };
                return Some((view, *item));
            }
        }
        if let Some(found) = self.all_found(expr) {
            let found = found?;
            let Type::Array(item) = found.ty.clone() else {
                unreachable!("all that is found makes a list");
            };
            return Some((found, *item));
        }
        let iterable = self.iterable(expr)?;
        let item = match &iterable.ty {
            Type::Array(item) | Type::Set(item) => (**item).clone(),
            Type::Nullable(_) => return self.may_be_null(expr, &iterable.ty),
            Type::Map(..) => {
                let message = "a `Map` cannot be looped over directly";
                let help = "write `for (const [key, value] of map)`, or loop over `map.keys()` \
                            or `map.values()`";
                return self.fail_with_help(expr.pos, message, help);
            }
            other => {
                let found = type_name(other);
                let message = format!(
                    "`for ... of`, `...` and `Array.from` need an array or a set, not `{found}`"
                );
                return self.fail(expr.pos, message);
            }
        };
        Some((iterable, item))
    }

    /// The map whose pairs `for (const [k, v] of ...)` goes through, written as
    /// the map itself or as its `entries()`, with the types of a pair.
    pub(crate) fn pairs(&mut self, expr: &ast::Expr) -> Option<(typed::Expr, Type, Type)> {
        let map = match &expr.kind {
            ExprKind::MethodCall {
                object,
                method,
                args,
            } if method == "entries" && args.is_empty() => object,
            _ => expr,
        };
        let checked = self.value(map, None)?;
        match &checked.ty {
            Type::Map(key, value) => {
                let (key, value) = ((**key).clone(), (**value).clone());
                Some((checked, key, value))
            }
            Type::Nullable(_) => self.may_be_null(map, &checked.ty),
            other => {
                let found = type_name(other);
                let message = format!("only a map gives pairs, found `{found}`");
                self.fail(expr.pos, message)
            }
        }
    }
}
