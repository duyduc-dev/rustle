//! What `for ... of` goes through.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::Access;
use tsrs_frontend::ast::{self, ExprKind, Type};

impl Checker {
    /// The value after `of`, and the type of each item: of an array, a set, a
    /// string, or the keys or values of a map.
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
                let Type::Array(item, _) = view.ty.clone() else {
                    unreachable!("a view is typed as a list");
                };
                return Some((view, *item));
            }
            // The keys and the values of a set are its items.
            if let Type::Set(item) = &owner.ty {
                let item = (**item).clone();
                return Some((owner, item));
            }
        }
        if let Some(found) = self.all_found(expr) {
            let found = found?;
            let Type::Array(item, _) = found.ty.clone() else {
                unreachable!("all that is found makes a list");
            };
            return Some((found, *item));
        }
        let mut iterable = self.iterable(expr)?;
        // A string is gone through by its characters, which it never changes.
        if iterable.ty.is_string() {
            iterable = characters(iterable);
        }
        let item = match &iterable.ty {
            Type::Array(item, _) | Type::Set(item) => (**item).clone(),
            Type::Nullable(..) => return self.may_be_null(expr, &iterable.ty),
            Type::Map(..) => {
                let message = "a `Map` cannot be looped over directly";
                let help = "write `for (const [key, value] of map)`, or loop over `map.keys()` \
                            or `map.values()`";
                return self.fail_with_help(expr.pos, message, help);
            }
            Type::Tuple(_) => {
                let message = format!(
                    "a `{}` cannot be looped over: take its items apart with `const [a, b] = p`",
                    type_name(&iterable.ty)
                );
                return self.fail(expr.pos, message);
            }
            other => {
                let found = type_name(other);
                let message = format!(
                    "`for ... of`, `...` and `Array.from` need an array, a set or a string, \
                     not `{found}`"
                );
                return self.fail(expr.pos, message);
            }
        };
        Some((iterable, item))
    }

    /// What `for (const [a, b] of ...)` goes through, with the types of a pair:
    /// a map, written as itself or as its `entries()`, or the `entries()` of an
    /// array.
    pub(crate) fn pairs(&mut self, expr: &ast::Expr) -> Option<(typed::Expr, Type, Type)> {
        // `Object.entries(record)`: the key as text, and the value.
        if let ExprKind::ObjectView {
            object,
            view: ast::ObjectViewKind::Entries,
        } = &expr.kind
        {
            let record = self.value(object, None)?;
            let Type::Record(held, _) = &record.ty else {
                let found = type_name(&record.ty);
                let message = format!("`Object.entries` takes a `Record`, found `{found}`");
                return self.fail(expr.pos, message);
            };
            let held = (**held).clone();
            return Some((record, Type::String, held));
        }
        let (source, entries) = match &expr.kind {
            ExprKind::MethodCall {
                object,
                method,
                args,
            } if method == "entries" && args.is_empty() => (&**object, true),
            _ => (expr, false),
        };
        let checked = self.value(source, None)?;
        match &checked.ty {
            Type::Map(key, value) => {
                let (key, value) = ((**key).clone(), (**value).clone());
                Some((checked, key, value))
            }
            Type::Array(item, _) if entries => {
                let item = (**item).clone();
                Some((checked, Type::I32, item))
            }
            // An array of pairs: `for (const [name, value] of [["a", 1]])`.
            Type::Array(item, _) if matches!(&**item, Type::Tuple(parts) if parts.len() == 2) => {
                let Type::Tuple(parts) = &**item else {
                    return None;
                };
                let (first, second) = (parts[0].clone(), parts[1].clone());
                Some((checked, first, second))
            }
            Type::Nullable(..) => self.may_be_null(source, &checked.ty),
            other => {
                let found = type_name(other);
                let message = format!("only a map or `entries()` gives pairs, found `{found}`");
                self.fail(expr.pos, message)
            }
        }
    }
}

/// The characters of a string, as an array of strings.
fn characters(text: typed::Expr) -> typed::Expr {
    typed::Expr {
        ty: Type::Array(Box::new(Type::String), Access::Full),
        kind: typed::ExprKind::StringCall {
            object: Box::new(text),
            method: typed::StringMethod::Characters,
            args: Vec::new(),
        },
    }
}
