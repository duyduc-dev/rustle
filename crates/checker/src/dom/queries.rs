//! Finding elements by a selector.

use crate::dom::dom;
use crate::dom::literal;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use crate::typed::DomOp;
use tsrs_frontend::ast::Access;
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

impl Checker {
    /// A query as the frontend writes it down: on `document`, or with the
    /// element as the first argument.
    pub(crate) fn query_from(
        &mut self,
        pos: Pos,
        within: bool,
        input: bool,
        all: bool,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if !within {
            return self.query(pos, None, input, all, args);
        }
        let (element, args) = args.split_first().expect("the element comes first");
        let element = self.element_to_search(pos, element)?;
        self.query(pos, Some(element), input, all, args)
    }

    /// `querySelector(selector)` or `querySelectorAll(selector)`, within
    /// `element` if there is one.
    pub(crate) fn query(
        &mut self,
        pos: Pos,
        element: Option<typed::Expr>,
        input: bool,
        all: bool,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let name = if all {
            "querySelectorAll"
        } else {
            "querySelector"
        };
        let [selector] = args else {
            self.wrong_argument_count(pos, name, 1, args.len());
            return None;
        };
        // As in TS, the selector "input" finds inputs.
        let input = input || literal(selector).as_deref() == Some("input");
        let selector = self.expect(selector, &Type::String)?;
        let found = Box::new(if input { Type::Input } else { Type::Element });
        let ty = if all {
            Type::Array(found, Access::Full)
        } else {
            Type::Nullable(found, Nothing::Null)
        };
        let within = element.is_some();
        let values = element.into_iter().chain([selector]).collect();
        let op = DomOp::QuerySelector { within, input, all };
        Some(dom(op, ty, values))
    }

    /// `expr` as the items of a `querySelectorAll`, if it is one. It may only be
    /// gone through, since JS does not give an array.
    pub(crate) fn all_found(&mut self, expr: &ast::Expr) -> Option<Option<typed::Expr>> {
        match &expr.kind {
            ExprKind::Document {
                op:
                    DomOp::QuerySelector {
                        within,
                        input,
                        all: true,
                    },
                args,
            } => Some(self.query_from(expr.pos, *within, *input, true, args)),
            ExprKind::MethodCall {
                object,
                method,
                args,
            } if method == "querySelectorAll" => {
                let Some(owner) = self.value(object, None) else {
                    return Some(None);
                };
                // A class may have a method of this name.
                matches!(owner.ty, Type::Element | Type::Input)
                    .then(|| self.query(expr.pos, Some(owner), false, true, args))
            }
            _ => None,
        }
    }

    /// `element.closest(selector)`
    pub(crate) fn closest(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        input: bool,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let [selector] = args else {
            self.wrong_argument_count(pos, "closest", 1, args.len());
            return None;
        };
        // As in TS, the selector "input" finds inputs.
        let input = input || literal(selector).as_deref() == Some("input");
        let selector = self.expect(selector, &Type::String)?;
        let found = Box::new(if input { Type::Input } else { Type::Element });
        let op = DomOp::Closest { input };
        Some(dom(
            op,
            Type::Nullable(found, Nothing::Null),
            vec![element, selector],
        ))
    }

    /// `closest` with a type argument, where the element comes first.
    pub(crate) fn closest_from(
        &mut self,
        pos: Pos,
        input: bool,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let (element, args) = args.split_first().expect("the element comes first");
        let element = self.element_to_search(pos, element)?;
        self.closest(pos, element, input, args)
    }

    fn element_to_search(&mut self, pos: Pos, element: &ast::Expr) -> Option<typed::Expr> {
        let element = self.value(element, None)?;
        if !matches!(element.ty, Type::Element | Type::Input) {
            let found = type_name(&element.ty);
            let message = format!("only an element can be searched, not a `{found}`");
            return self.fail(pos, message);
        }
        Some(element)
    }

    pub(crate) fn needs_array_from<T>(&mut self, pos: Pos) -> Option<T> {
        let message = "`querySelectorAll` does not give an array";
        let help = "write `Array.from(...querySelectorAll(...))`, or loop over it with \
                    `for ... of`";
        self.fail_with_help(pos, message, help)
    }
}
