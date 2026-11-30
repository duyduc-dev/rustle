//! `document`, and finding elements.

use crate::dom::dom;
use crate::dom::literal;
use crate::state::Checker;
use crate::typed;
use crate::typed::DomOp;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `document.getElementById(id)`, `createElement(tag)` or
    /// `querySelector(selector)`.
    pub(crate) fn document_call(
        &mut self,
        pos: Pos,
        op: DomOp,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        match op {
            DomOp::QuerySelector { within, .. } => return self.query(pos, within, None, args),
            DomOp::SetTimer { repeats } => return self.set_timer(pos, repeats, args),
            DomOp::ClearTimer { repeats } => return self.clear_timer(pos, repeats, args),
            _ => {}
        }
        let (name, ty) = match op {
            DomOp::GetElementById => ("getElementById", Type::Nullable(Box::new(Type::Element))),
            // As in TS, the type follows from the tag when it is written here.
            _ if args.first().and_then(literal).as_deref() == Some("input") => {
                ("createElement", Type::Input)
            }
            _ => ("createElement", Type::Element),
        };
        let [arg] = args else {
            self.wrong_argument_count(pos, name, 1, args.len());
            return None;
        };
        let arg = self.expect(arg, &Type::String)?;
        Some(dom(op, ty, vec![arg]))
    }

    /// `querySelector(selector)`, within `element` if there is one.
    pub(crate) fn query(
        &mut self,
        pos: Pos,
        within: bool,
        element: Option<typed::Expr>,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let [selector] = args else {
            self.wrong_argument_count(pos, "querySelector", 1, args.len());
            return None;
        };
        // As in TS, the selector "input" finds an input.
        let input = literal(selector).as_deref() == Some("input");
        let selector = self.expect(selector, &Type::String)?;
        let found = if input { Type::Input } else { Type::Element };
        let values = element.into_iter().chain([selector]).collect();
        let op = DomOp::QuerySelector { within, input };
        Some(dom(op, Type::Nullable(Box::new(found)), values))
    }
}

/// Where an input is wanted, as in `const x: HTMLInputElement | null =
/// document.querySelector("#name");`, TS takes the query to find one. So does
/// tsrs, and the program stops if what is found is something else.
pub(crate) fn as_input_query(found: typed::Expr, wanted: &Type) -> typed::Expr {
    match found.kind {
        typed::ExprKind::Dom {
            op: DomOp::QuerySelector { within, .. },
            args,
        } if *wanted == Type::Input => {
            let op = DomOp::QuerySelector {
                within,
                input: true,
            };
            dom(op, Type::Nullable(Box::new(Type::Input)), args)
        }
        kind => typed::Expr { ty: found.ty, kind },
    }
}
