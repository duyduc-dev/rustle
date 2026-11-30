//! `document`.

use crate::dom::dom;
use crate::dom::literal;
use crate::state::Checker;
use crate::typed;
use crate::typed::DomOp;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `document.getElementById(id)` or `document.createElement(tag)`.
    pub(crate) fn document_call(
        &mut self,
        pos: Pos,
        op: DomOp,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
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
}
