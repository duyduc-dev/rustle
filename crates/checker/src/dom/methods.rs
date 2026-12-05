//! Methods of elements, and listeners.

use crate::dom::MEMBERS;
use crate::dom::dom;
use crate::dom::literal;
use crate::state::Checker;
use crate::typed;
use crate::typed::Adding;
use crate::typed::DomOp;
use crate::typed::EventKind;
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

const EVENTS: &str = "write the name here: \"click\", \"dblclick\", \"input\", \"change\", \
     \"keydown\", \"keyup\", \"submit\", \"focus\", \"blur\", \"mouseenter\" or \"mouseleave\"";

fn event_named(name: &str) -> Option<EventKind> {
    Some(match name {
        "click" => EventKind::Click,
        "dblclick" => EventKind::Dblclick,
        "input" => EventKind::Input,
        "change" => EventKind::Change,
        "keydown" => EventKind::Keydown,
        "keyup" => EventKind::Keyup,
        "submit" => EventKind::Submit,
        "focus" => EventKind::Focus,
        "blur" => EventKind::Blur,
        "mouseenter" => EventKind::Mouseenter,
        "mouseleave" => EventKind::Mouseleave,
        _ => return None,
    })
}

impl Checker {
    pub(crate) fn element_method(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let text_or_null = Type::Nullable(Box::new(Type::String), Nothing::Null);
        // What the method takes besides the element, and what it gives.
        let (op, params, result) = match method {
            // JS returns the child. Nothing is returned here.
            "appendChild" => (DomOp::AppendChild, vec![Type::Element], Type::Void),
            "remove" => (DomOp::Remove, vec![], Type::Void),
            "scrollIntoView" => (DomOp::ScrollIntoView, vec![], Type::Void),
            "getBoundingClientRect" => (DomOp::BoundingRect, vec![], Type::Rect),
            "getAttribute" => (DomOp::GetAttribute, vec![Type::String], text_or_null),
            "setAttribute" => (
                DomOp::SetAttribute,
                vec![Type::String, Type::String],
                Type::Void,
            ),
            "insertAdjacentHTML" => (
                DomOp::InsertHtml,
                vec![Type::String, Type::String],
                Type::Void,
            ),
            "removeAttribute" => (DomOp::RemoveAttribute, vec![Type::String], Type::Void),
            "append" => return self.children(element, Adding::Append, args),
            "prepend" => return self.children(element, Adding::Prepend, args),
            "replaceChildren" => return self.children(element, Adding::Replace, args),
            "after" => return self.children(element, Adding::After, args),
            "before" => return self.children(element, Adding::Before, args),
            "cloneNode" => return self.clone_node(pos, element, args),
            "addEventListener" => return self.add_listener(pos, element, args),
            "querySelector" => return self.query(pos, Some(element), false, false, args),
            "querySelectorAll" => return self.needs_array_from(pos),
            "closest" => return self.closest(pos, element, false, args),
            "matches" => (DomOp::Matches, vec![Type::String], Type::Boolean),
            "focus" => (DomOp::Focus, vec![], Type::Void),
            "blur" => (DomOp::Blur, vec![], Type::Void),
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

    /// `append(a, b)`, `prepend(a, b)` and `replaceChildren(a, b)`: any number of
    /// elements.
    fn children(
        &mut self,
        element: typed::Expr,
        adding: Adding,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .map(|arg| self.expect(arg, &Type::Element))
            .collect();
        let mut values = vec![element];
        for value in checked {
            values.push(value?);
        }
        Some(dom(DomOp::Children(adding), Type::Void, values))
    }

    /// `cloneNode()` or `cloneNode(deep)`.
    fn clone_node(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if args.len() > 1 {
            self.argument_range(pos, "cloneNode", args.len(), 0, 1)?;
        }
        let deep = match args {
            [deep] => self.expect(deep, &Type::Boolean)?,
            _ => typed::Expr {
                ty: Type::Boolean,
                kind: typed::ExprKind::Boolean(false),
            },
        };
        // A copy of an input is an input.
        let ty = element.ty.clone();
        Some(dom(DomOp::Clone, ty, vec![element, deep]))
    }

    pub(crate) fn add_listener(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let [name, listener] = args else {
            self.wrong_argument_count(pos, "addEventListener", 2, args.len());
            return None;
        };
        let Some(event) = literal(name).and_then(|name| event_named(&name)) else {
            return self.fail_with_help(name.pos, "this event is not supported", EVENTS);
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
        // The events whose listeners may receive them.
        let received = match event {
            EventKind::Keydown | EventKind::Keyup => Some(Type::KeyboardEvent),
            EventKind::Submit => Some(Type::SubmitEvent),
            _ => None,
        };
        if with_event && received.is_none() {
            return self.fail_with_help(
                listener.pos,
                "only a `keydown`, `keyup` or `submit` listener can receive the event",
                "remove the parameter",
            );
        }
        let expected = Type::Function {
            params: received.into_iter().filter(|_| with_event).collect(),
            returns: Box::new(Type::Void),
        };
        let listener = self.expect(listener, &expected)?;
        let op = DomOp::Listen { event, with_event };
        Some(dom(op, Type::Void, vec![element, listener]))
    }

    /// `event.preventDefault()`
    pub(crate) fn prevent_default(
        &mut self,
        pos: Pos,
        event: typed::Expr,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if !args.is_empty() {
            self.wrong_argument_count(pos, "preventDefault", 0, args.len());
            return None;
        }
        Some(dom(DomOp::PreventDefault, Type::Void, vec![event]))
    }
}
