//! The methods of arrays.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, ArrayMethod, ListMethod};
use tsrs_frontend::ast::{self, Pos, Type};

const METHODS: &str = "arrays support `push`, `pop`, `shift`, `unshift`, `map`, `filter`, \
     `forEach`, `reduce`, `reduceRight`, `flatMap`, `some`, `every`, `find`, `findIndex`, \
     `findLast`, `findLastIndex`, `sort`, `indexOf`, \
     `lastIndexOf`, `includes`, `at`, `join`, `slice`, `concat`, `reverse`, `splice` and \
     `flat` so far";

/// The methods that take a callback, apart from `find` and `sort`.
fn callback_method(name: &str) -> Option<ArrayMethod> {
    Some(match name {
        "map" => ArrayMethod::Map,
        "filter" => ArrayMethod::Filter,
        "forEach" => ArrayMethod::ForEach,
        "reduce" => ArrayMethod::Reduce,
        "reduceRight" => ArrayMethod::ReduceRight,
        "flatMap" => ArrayMethod::FlatMap,
        "some" => ArrayMethod::Some,
        "every" => ArrayMethod::Every,
        "findIndex" => ArrayMethod::FindIndex,
        "findLastIndex" => ArrayMethod::FindLastIndex,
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
        before_fallback: bool,
    ) -> Option<typed::Expr> {
        if let Some(method) = callback_method(name) {
            return self.array_call(pos, object, element, name, method, args);
        }
        if let Some(method) = list_method(name) {
            return self.list_call(pos, object, element, name, method, args);
        }
        match name {
            "push" => self.push(pos, object, &element, args),
            "pop" | "shift" => self.take_end(pos, object, element, name, args),
            "unshift" => self.unshift(pos, object, &element, args),
            "sort" => self.sort(pos, object, element, args),
            "at" if before_fallback => self.array_at(pos, object, element, args),
            "at" => self.at_needs_fallback(pos),
            "find" | "findLast" if before_fallback => {
                let method = if name == "find" {
                    ArrayMethod::Find
                } else {
                    ArrayMethod::FindLast
                };
                self.array_call(pos, object, element, name, method, args)
            }
            "find" | "findLast" => {
                let help = format!(
                    "write `const found: Item | null = items.{name}(...) ?? null;`, or use \
                     `{name}Index`"
                );
                let message =
                    format!("`{name}` can return `undefined`: give it a fallback with `??`");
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

    /// `pop` takes the last item away, `shift` the first.
    fn take_end(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        name: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if !args.is_empty() {
            self.wrong_argument_count(pos, name, 0, args.len());
            return None;
        }
        let object = Box::new(object);
        let kind = if name == "pop" {
            typed::ExprKind::Pop(object)
        } else {
            typed::ExprKind::Shift(object)
        };
        Some(typed::Expr { ty: element, kind })
    }

    fn unshift(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: &Type,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let [arg] = args else {
            self.wrong_argument_count(pos, "unshift", 1, args.len());
            return None;
        };
        Some(typed::Expr {
            ty: Type::I32,
            kind: typed::ExprKind::Unshift {
                value: Box::new(self.expect(arg, element)?),
                object: Box::new(object),
            },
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
        "lastIndexOf" => ListMethod::LastIndexOf,
        "flat" => ListMethod::Flat,
        "splice" => ListMethod::Splice,
        _ => return None,
    })
}
