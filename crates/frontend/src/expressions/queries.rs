//! `querySelector` and `querySelectorAll` as written on `document`, or with a
//! type argument.

use crate::ast::Type;
use crate::ast::{DomOp, ExprKind};
use crate::lower::{Lowered, Lowerer};
use crate::types::page_type;
use oxc_ast::ast::{self as js, TSType};

/// `Some(true)` for `querySelectorAll`, `Some(false)` for `querySelector`.
pub(crate) fn query_method(name: &str) -> Option<bool> {
    match name {
        "querySelector" => Some(false),
        "querySelectorAll" => Some(true),
        _ => None,
    }
}

impl Lowerer {
    /// `within.querySelector<T>(...)`, where `within` is `None` for `document`.
    pub(crate) fn query(
        &mut self,
        node: &js::CallExpression,
        within: Option<&js::Expression>,
        all: bool,
    ) -> Lowered<ExprKind> {
        let input = match &node.type_arguments {
            Some(arguments) => match arguments.params.as_slice() {
                [only] => self.queried_input(only)?,
                _ => return Err(self.error(node.span, "one type is expected here")),
            },
            None => false,
        };
        self.uses_dom.set(true);
        let mut args = Vec::new();
        if let Some(element) = within {
            args.push(self.expression(element)?);
        }
        args.extend(self.arguments(&node.arguments)?);
        let op = DomOp::QuerySelector {
            within: within.is_some(),
            input,
            all,
        };
        Ok(ExprKind::Document { op, args })
    }

    /// `element.closest<T>(selector)`
    pub(crate) fn closest_of(
        &mut self,
        node: &js::CallExpression,
        element: &js::Expression,
    ) -> Lowered<ExprKind> {
        let ExprKind::Document {
            op: DomOp::QuerySelector { input, .. },
            args,
        } = self.query(node, Some(element), false)?
        else {
            unreachable!("a query was made");
        };
        let op = DomOp::Closest { input };
        Ok(ExprKind::Document { op, args })
    }

    /// Is the type asked for an `<input>`?
    fn queried_input(&self, ty: &TSType) -> Lowered<bool> {
        if let TSType::TSTypeReference(reference) = ty {
            match page_type(reference) {
                Some(Type::Element) => return Ok(false),
                Some(Type::Input) => return Ok(true),
                _ => {}
            }
        }
        let message = "only `HTMLElement` and `HTMLInputElement` can be asked for";
        Err(self.error(oxc_span::GetSpan::span(ty), message))
    }
}
