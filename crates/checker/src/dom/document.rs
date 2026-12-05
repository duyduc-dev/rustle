//! The calls on `document`.

use crate::dom::dom;
use crate::dom::literal;
use crate::state::Checker;
use crate::typed;
use crate::typed::DomOp;
use crate::typed::StorageAction;
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `localStorage.getItem(key)` and the rest. Keys and values are texts.
    fn storage_call(
        &mut self,
        pos: Pos,
        op: DomOp,
        action: StorageAction,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let (name, count, ty) = match action {
            StorageAction::Get => (
                "getItem",
                1,
                Type::Nullable(Box::new(Type::String), Nothing::Null),
            ),
            StorageAction::Set => ("setItem", 2, Type::Void),
            StorageAction::Remove => ("removeItem", 1, Type::Void),
            StorageAction::Clear => ("clear", 0, Type::Void),
        };
        if args.len() != count {
            self.wrong_argument_count(pos, name, count, args.len());
            return None;
        }
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .map(|arg| self.expect(arg, &Type::String))
            .collect();
        let args = checked.into_iter().collect::<Option<Vec<_>>>()?;
        Some(dom(op, ty, args))
    }

    /// `document.getElementById(id)`, `createElement(tag)` or
    /// `querySelector(selector)`.
    pub(crate) fn document_call(
        &mut self,
        pos: Pos,
        op: DomOp,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        match op {
            DomOp::QuerySelector { all: true, .. } => return self.needs_array_from(pos),
            DomOp::Closest { input } => return self.closest_from(pos, input, args),
            DomOp::QuerySelector { within, input, .. } => {
                return self.query_from(pos, within, input, false, args);
            }
            DomOp::SetTimer { repeats } => return self.set_timer(pos, repeats, args),
            DomOp::ClearTimer { repeats } => return self.clear_timer(pos, repeats, args),
            DomOp::Storage { action, .. } => return self.storage_call(pos, op, action, args),
            DomOp::Body => return Some(dom(op, Type::Element, Vec::new())),
            _ => {}
        }
        let (name, ty) = match op {
            DomOp::GetElementById => (
                "getElementById",
                Type::Nullable(Box::new(Type::Element), Nothing::Null),
            ),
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

/// Where an input is wanted, as in `const x: HTMLInputElement | null =
/// document.querySelector("#name");`, TS takes the query to find one. So does
/// tsrs, and the program stops if what is found is something else.
pub(crate) fn as_input_query(found: typed::Expr, wanted: &Type) -> typed::Expr {
    match found.kind {
        typed::ExprKind::Dom {
            op: DomOp::QuerySelector {
                within, all: false, ..
            },
            args,
        } if *wanted == Type::Input => {
            let op = DomOp::QuerySelector {
                within,
                input: true,
                all: false,
            };
            dom(
                op,
                Type::Nullable(Box::new(Type::Input), Nothing::Null),
                args,
            )
        }
        kind => typed::Expr { ty: found.ty, kind },
    }
}
