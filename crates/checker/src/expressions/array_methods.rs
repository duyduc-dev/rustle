//! The methods of arrays.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, ArrayMethod, ListMethod};
use tsrs_frontend::ast::{self, Access, Pos, Type};

const METHODS: &str = "arrays support `push`, `pop`, `shift`, `unshift`, `map`, `filter`, \
     `forEach`, `reduce`, `reduceRight`, `flatMap`, `some`, `every`, `find`, `findIndex`, \
     `findLast`, `findLastIndex`, `sort`, `indexOf`, \
     `lastIndexOf`, `includes`, `at`, `join`, `slice`, `concat`, `reverse`, `splice`, `toSpliced`, `with` and \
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
        wanted: Option<&Type>,
    ) -> Option<typed::Expr> {
        self.allows_method(pos, &object.ty, name)?;
        if let Some(method) = callback_method(name) {
            return self.array_call(pos, object, element, (name, method), args, wanted);
        }
        if let Some(method) = list_method(name) {
            return self.list_call(pos, object, element, name, method, args);
        }
        match name {
            "push" | "unshift" => self.add_ends(pos, object, &element, name, args),
            "pop" | "shift" => self.take_end(pos, object, element, name, args),
            "sort" => self.sort(pos, object, element, args),
            "at" => self.array_at(pos, object, element, args),
            "find" | "findLast" => {
                let method = if name == "find" {
                    ArrayMethod::Find
                } else {
                    ArrayMethod::FindLast
                };
                self.array_call(pos, object, element, (name, method), args, wanted)
            }
            _ => {
                let found = type_name(&object.ty);
                let message = format!("method `{name}` is not supported on `{found}`");
                self.fail_with_help(pos, message, METHODS)
            }
        }
    }

    /// `push` adds at the end, `unshift` at the start.
    fn add_ends(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: &Type,
        name: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let (value, many) = self.added(pos, element, args)?;
        let (object, value) = (Box::new(object), Box::new(value));
        let kind = if name == "push" {
            typed::ExprKind::Push {
                object,
                value,
                many,
            }
        } else {
            typed::ExprKind::Unshift {
                object,
                value,
                many,
            }
        };
        Some(typed::Expr {
            ty: Type::I32,
            kind,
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

    /// The value `push` or `unshift` adds, and whether it is a list of them: more
    /// than one argument, or a spread, is written as an array of what is added.
    fn added(
        &mut self,
        pos: Pos,
        element: &Type,
        args: &[ast::Expr],
    ) -> Option<(typed::Expr, bool)> {
        match args {
            [one] if !matches!(one.kind, ast::ExprKind::Spread(_)) => {
                Some((self.expect(one, element)?, false))
            }
            _ => {
                let array = Type::Array(Box::new(element.clone()), Access::Full);
                let items = self.array_literal(pos, args, Some(&array), false)?;
                Some((items, true))
            }
        }
    }
}

pub(crate) fn list_method(name: &str) -> Option<ListMethod> {
    Some(match name {
        "indexOf" => ListMethod::IndexOf,
        "includes" => ListMethod::Includes,
        // `toString()` is `join()`, which takes no separator.
        "join" | "toString" => ListMethod::Join,
        "slice" => ListMethod::Slice,
        "concat" => ListMethod::Concat,
        "reverse" => ListMethod::Reverse,
        "fill" => ListMethod::Fill,
        "lastIndexOf" => ListMethod::LastIndexOf,
        "flat" => ListMethod::Flat,
        "splice" => ListMethod::Splice,
        "toSpliced" => ListMethod::ToSpliced,
        "with" => ListMethod::With,
        // `values()` is a copy, as `slice()` is.
        "values" => ListMethod::Slice,
        "keys" => ListMethod::Keys,
        "entries" => ListMethod::Entries,
        _ => return None,
    })
}
