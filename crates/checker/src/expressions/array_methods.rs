//! The methods of arrays.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, ArrayMethod, ListMethod};
use tsrs_frontend::ast::{self, Pos, Type};

const METHODS: &str = "arrays support `push`, `pop`, `map`, `filter`, `forEach`, \
     `reduce`, `some`, `every`, `find`, `findIndex`, `sort`, `indexOf`, `includes`, \
     `join`, `slice`, `concat` and `reverse` so far";

/// The methods that take a callback, apart from `find` and `sort`.
fn callback_method(name: &str) -> Option<ArrayMethod> {
    Some(match name {
        "map" => ArrayMethod::Map,
        "filter" => ArrayMethod::Filter,
        "forEach" => ArrayMethod::ForEach,
        "reduce" => ArrayMethod::Reduce,
        "some" => ArrayMethod::Some,
        "every" => ArrayMethod::Every,
        "findIndex" => ArrayMethod::FindIndex,
        _ => return None,
    })
}

impl Checker {
    /// `object.name(args)` where `object` is an array of `element`.
    pub(crate) fn array_member(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        name: &str,
        args: &[ast::Expr],
        or_null: bool,
    ) -> Option<typed::Expr> {
        if let Some(method) = callback_method(name) {
            return self.array_call(pos, object, element, name, method, args);
        }
        if let Some(method) = list_method(name) {
            return self.list_call(pos, object, element, name, method, args);
        }
        match name {
            "push" => self.push(pos, object, &element, args),
            "pop" => self.pop(pos, object, element, args),
            "sort" => self.sort(pos, object, element, args),
            "find" if or_null => {
                self.array_call(pos, object, element, name, ArrayMethod::Find, args)
            }
            "find" => {
                let help = "write `const found: Item | null = items.find(...) ?? null;`, \
                            or use `findIndex`";
                let message = "`find` can return `undefined`, which tsrs does not have";
                self.fail_with_help(pos, message, help)
            }
            _ => {
                let found = type_name(&object.ty);
                let message = format!("method `{name}` is not supported on `{found}`");
                self.fail_with_help(pos, message, METHODS)
            }
        }
    }

    fn push(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: &Type,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let [arg] = args else {
            self.wrong_argument_count(pos, "push", 1, args.len());
            return None;
        };
        Some(typed::Expr {
            ty: Type::I32,
            kind: typed::ExprKind::Push {
                value: Box::new(self.expect(arg, element)?),
                object: Box::new(object),
            },
        })
    }

    fn pop(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if !args.is_empty() {
            self.wrong_argument_count(pos, "pop", 0, args.len());
            return None;
        }
        Some(typed::Expr {
            ty: element,
            kind: typed::ExprKind::Pop(Box::new(object)),
        })
    }
}

pub(crate) fn list_method(name: &str) -> Option<ListMethod> {
    Some(match name {
        "indexOf" => ListMethod::IndexOf,
        "includes" => ListMethod::Includes,
        "join" => ListMethod::Join,
        "slice" => ListMethod::Slice,
        "concat" => ListMethod::Concat,
        "reverse" => ListMethod::Reverse,
        _ => return None,
    })
}
