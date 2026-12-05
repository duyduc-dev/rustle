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
        if name == "flat" && args.len() == 1 {
            return self.flat_deep(pos, object, element, &args[0]);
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

    /// `flat(depth)` is `flat()` that many times, as far as there are arrays inside
    /// arrays: the depth is a number written out, or `Infinity`.
    fn flat_deep(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        depth: &ast::Expr,
    ) -> Option<typed::Expr> {
        let levels = match &depth.kind {
            ast::ExprKind::Number(n) if *n >= 0.0 && n.fract() == 0.0 && *n <= 1e6 => *n as usize,
            ast::ExprKind::NumberOp {
                func: tsrs_frontend::ast::NumberFn::PositiveInfinity,
                ..
            } => usize::MAX,
            _ => {
                let message =
                    "the depth of `flat` must be a whole number written out, or `Infinity`";
                return self.fail_with_help(
                    depth.pos,
                    message,
                    "the type of the result follows from it",
                );
            }
        };
        if levels == 0 {
            // Nothing is opened, but the result is a new array.
            return self.list_call(pos, object, element, "slice", ListMethod::Slice, &[]);
        }
        let (mut result, mut item) = (object, element);
        for _ in 0..levels {
            let Type::Array(inner, _) = &item else {
                break;
            };
            let inner = (**inner).clone();
            result = self.list_call(pos, result, item, "flat", ListMethod::Flat, &[])?;
            item = inner;
        }
        Some(result)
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
