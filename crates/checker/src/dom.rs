//! The page: `document`, elements, and click listeners.
//!
//! Only a small part of the DOM is supported, under its real names.

use tsrs_frontend::ast::{self, AssignOp, ExprKind, Pos, Type};

use crate::typed::{self, DomOp};
use crate::{Checker, Place};

const METHODS: &str = "elements support `textContent`, `appendChild` and `addEventListener` so far";

fn dom(op: DomOp, ty: Type, args: Vec<typed::Expr>) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::Dom { op, args },
    }
}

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
            _ => ("createElement", Type::Element),
        };
        let [arg] = args else {
            self.wrong_argument_count(pos, name, 1, args.len());
            return None;
        };
        let arg = self.expect(arg, &Type::String)?;
        Some(dom(op, ty, vec![arg]))
    }

    pub(crate) fn element_method(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        match method {
            // JS returns the child. Nothing is returned here.
            "appendChild" => {
                let [child] = args else {
                    self.wrong_argument_count(pos, method, 1, args.len());
                    return None;
                };
                let child = self.expect(child, &Type::Element)?;
                Some(dom(DomOp::AppendChild, Type::Void, vec![element, child]))
            }
            "addEventListener" => {
                let [event, listener] = args else {
                    self.wrong_argument_count(pos, method, 2, args.len());
                    return None;
                };
                let click = "click".encode_utf16().collect::<Vec<u16>>();
                if !matches!(&event.kind, ExprKind::String(units) if *units == click) {
                    return self.fail(event.pos, "only `\"click\"` listeners are supported so far");
                }
                // JS ignores a function that is already listening. A function
                // written here is new every time, so there is nothing to ignore.
                if !matches!(listener.kind, ExprKind::Arrow(_)) {
                    return self.fail_with_help(
                        listener.pos,
                        "a listener must be an arrow function written here",
                        "write `(): void => { ... }` and call your function inside it",
                    );
                }
                let expected = Type::Function {
                    params: Vec::new(),
                    returns: Box::new(Type::Void),
                };
                let listener = self.expect(listener, &expected)?;
                Some(dom(DomOp::OnClick, Type::Void, vec![element, listener]))
            }
            _ => {
                let message = format!("method `{method}` is not supported on `HTMLElement`");
                self.fail_with_help(pos, message, METHODS)
            }
        }
    }

    pub(crate) fn element_property(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        property: &str,
    ) -> Option<typed::Expr> {
        if property == "textContent" {
            return Some(dom(DomOp::Text, Type::String, vec![element]));
        }
        let message = format!("property `{property}` is not supported on `HTMLElement`");
        self.fail_with_help(pos, message, METHODS)
    }

    /// `element.property = value`
    pub(crate) fn element_assignment_to(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        property: &str,
        op: AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        if property != "textContent" {
            let message = format!("property `{property}` of an `HTMLElement` cannot be assigned");
            return self.fail_with_help(pos, message, METHODS);
        }
        let place = Place::Field(property.to_string());
        // For `+=`, what comes back is the text to add.
        let value = self.assigned_value(pos, &Type::String, &place, op, value)?;
        let op = if op == AssignOp::Set {
            DomOp::SetText
        } else {
            DomOp::AppendText
        };
        Some(typed::StmtKind::Call(dom(
            op,
            Type::Void,
            vec![element, value],
        )))
    }
}
