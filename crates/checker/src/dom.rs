//! The page: `document`, elements, and listeners.
//!
//! Only a part of the DOM is supported, under its real names.

use tsrs_frontend::ast::{self, AssignOp, ExprKind, Pos, Type};

use crate::typed::{self, DomOp, ElementProperty, EventKind};
use crate::{Checker, Place};

const MEMBERS: &str = "elements support `textContent`, `className`, `id`, `appendChild`, `remove`, \
     `getAttribute`, `setAttribute`, `removeAttribute` and `addEventListener` so far";

const INPUT_HELP: &str = "only an `HTMLInputElement` has it: create one with \
     `const input: HTMLInputElement = document.createElement(\"input\");`";

fn dom(op: DomOp, ty: Type, args: Vec<typed::Expr>) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::Dom { op, args },
    }
}

/// The text of a string literal, if the expression is one.
fn literal(expr: &ast::Expr) -> Option<String> {
    match &expr.kind {
        ExprKind::String(units) => String::from_utf16(units).ok(),
        _ => None,
    }
}

/// The property of this name, with its type, and whether only inputs have it.
fn property_named(name: &str) -> Option<(ElementProperty, Type, bool)> {
    Some(match name {
        "textContent" => (ElementProperty::TextContent, Type::String, false),
        "className" => (ElementProperty::ClassName, Type::String, false),
        "id" => (ElementProperty::Id, Type::String, false),
        "value" => (ElementProperty::Value, Type::String, true),
        "checked" => (ElementProperty::Checked, Type::Boolean, true),
        _ => return None,
    })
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

    pub(crate) fn element_method(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let text_or_null = Type::Nullable(Box::new(Type::String));
        // What the method takes besides the element, and what it gives.
        let (op, params, result) = match method {
            // JS returns the child. Nothing is returned here.
            "appendChild" => (DomOp::AppendChild, vec![Type::Element], Type::Void),
            "remove" => (DomOp::Remove, vec![], Type::Void),
            "getAttribute" => (DomOp::GetAttribute, vec![Type::String], text_or_null),
            "setAttribute" => (
                DomOp::SetAttribute,
                vec![Type::String, Type::String],
                Type::Void,
            ),
            "removeAttribute" => (DomOp::RemoveAttribute, vec![Type::String], Type::Void),
            "addEventListener" => return self.add_listener(pos, element, args),
            _ => {
                let found = crate::type_name(&element.ty);
                let message = format!("method `{method}` is not supported on `{found}`");
                return self.fail_with_help(pos, message, MEMBERS);
            }
        };
        if args.len() != params.len() {
            self.wrong_argument_count(pos, method, params.len(), args.len());
            return None;
        }
        // Every argument is checked before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .zip(&params)
            .map(|(arg, param)| self.expect(arg, param))
            .collect();
        let mut values = vec![element];
        for value in checked {
            values.push(value?);
        }
        Some(dom(op, result, values))
    }

    fn add_listener(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let [name, listener] = args else {
            self.wrong_argument_count(pos, "addEventListener", 2, args.len());
            return None;
        };
        let event = match literal(name).as_deref() {
            Some("click") => EventKind::Click,
            Some("input") => EventKind::Input,
            Some("change") => EventKind::Change,
            Some("keydown") => EventKind::Keydown,
            _ => {
                return self.fail_with_help(
                    name.pos,
                    "this event is not supported",
                    "write the name here: \"click\", \"input\", \"change\" or \"keydown\"",
                );
            }
        };
        // JS ignores a function that is already listening. A function written
        // here is new every time, so there is nothing to ignore.
        let ExprKind::Arrow(arrow) = &listener.kind else {
            return self.fail_with_help(
                listener.pos,
                "a listener must be an arrow function written here",
                "write `(): void => { ... }` and call your function inside it",
            );
        };
        let with_event = !arrow.params.is_empty();
        if with_event && event != EventKind::Keydown {
            return self.fail_with_help(
                listener.pos,
                "only a `keydown` listener can receive the event",
                "remove the parameter",
            );
        }
        let expected = Type::Function {
            params: if with_event {
                vec![Type::KeyboardEvent]
            } else {
                Vec::new()
            },
            returns: Box::new(Type::Void),
        };
        let listener = self.expect(listener, &expected)?;
        let op = DomOp::Listen { event, with_event };
        Some(dom(op, Type::Void, vec![element, listener]))
    }

    pub(crate) fn element_property(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        name: &str,
    ) -> Option<typed::Expr> {
        let (property, ty) = self.find_property(pos, &element.ty, name, "is not supported on")?;
        Some(dom(DomOp::Read(property), ty, vec![element]))
    }

    fn find_property(
        &mut self,
        pos: Pos,
        element: &Type,
        name: &str,
        problem: &str,
    ) -> Option<(ElementProperty, Type)> {
        let found = crate::type_name(element);
        let message = format!("property `{name}` {problem} `{found}`");
        match property_named(name) {
            Some((_, _, true)) if *element != Type::Input => {
                self.fail_with_help(pos, message, INPUT_HELP)
            }
            Some((property, ty, _)) => Some((property, ty)),
            None => self.fail_with_help(pos, message, MEMBERS),
        }
    }

    /// `element.property = value`
    pub(crate) fn element_assignment_to(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        name: &str,
        op: AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let (property, ty) = self.find_property(pos, &element.ty, name, "cannot be assigned on")?;
        let place = Place::Field(name.to_string());
        // For `+=`, what comes back is the text to add.
        let value = self.assigned_value(pos, &ty, &place, op, value)?;
        let op = if op == AssignOp::Set {
            DomOp::Write(property)
        } else {
            DomOp::Append(property)
        };
        Some(typed::StmtKind::Call(dom(
            op,
            Type::Void,
            vec![element, value],
        )))
    }

    /// `event.key`
    pub(crate) fn event_property(
        &mut self,
        pos: Pos,
        event: typed::Expr,
        name: &str,
    ) -> Option<typed::Expr> {
        if name == "key" {
            return Some(dom(DomOp::Key, Type::String, vec![event]));
        }
        let message = format!("property `{name}` is not supported on `KeyboardEvent`");
        self.fail_with_help(pos, message, "`key` is the one property supported")
    }
}
