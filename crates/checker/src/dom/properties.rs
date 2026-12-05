//! Properties of elements and events.

use crate::dom::dom;
use crate::state::Checker;
use crate::state::Place;
use crate::typed;
use crate::typed::DomOp;
use crate::typed::ElementProperty;
use crate::typed::KeyFlag;
use crate::typed::RectPart;
use tsrs_frontend::ast::Access;
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, AssignOp, Pos, Type};

pub(crate) const MEMBERS: &str = "elements support `textContent`, `innerHTML`, `className`, `id`, `disabled`, `hidden`, `classList`, `style`, \
     `parentElement`, `offsetWidth`, `offsetHeight`, `offsetTop`, `offsetLeft`, `clientWidth`, `clientHeight`, `scrollWidth`, `scrollHeight`, `scrollTop`, `scrollLeft`, `children`, `childElementCount`, `firstElementChild`, `lastElementChild`, `nextElementSibling`, `previousElementSibling`, `appendChild`, `append`, `prepend`, `replaceChildren`, `remove`, `scrollIntoView`, `getBoundingClientRect`, `insertAdjacentHTML`, `after`, `before`, `cloneNode`, `querySelector`, `querySelectorAll`, `closest`, \
     `matches`, `focus`, `blur`, `getAttribute`, `setAttribute`, `removeAttribute` and `addEventListener` so far";

pub(crate) const INPUT_HELP: &str = "only an `HTMLInputElement` has it: create one with \
     `const input: HTMLInputElement = document.createElement(\"input\");`";

/// The property of this name, with its type, and whether only inputs have it.
pub(crate) fn property_named(name: &str) -> Option<(ElementProperty, Type, bool)> {
    Some(match name {
        "textContent" => (ElementProperty::TextContent, Type::String, false),
        "innerHTML" => (ElementProperty::InnerHtml, Type::String, false),
        "className" => (ElementProperty::ClassName, Type::String, false),
        "id" => (ElementProperty::Id, Type::String, false),
        "disabled" => (ElementProperty::Disabled, Type::Boolean, false),
        "hidden" => (ElementProperty::Hidden, Type::Boolean, false),
        "value" => (ElementProperty::Value, Type::String, true),
        "checked" => (ElementProperty::Checked, Type::Boolean, true),
        "parentElement" => {
            let parent = Type::Nullable(Box::new(Type::Element), Nothing::Null);
            (ElementProperty::Parent, parent, false)
        }
        "firstElementChild" => (ElementProperty::FirstChild, maybe_element(), false),
        "lastElementChild" => (ElementProperty::LastChild, maybe_element(), false),
        "nextElementSibling" => (ElementProperty::NextSibling, maybe_element(), false),
        "previousElementSibling" => (ElementProperty::PreviousSibling, maybe_element(), false),
        "childElementCount" => (ElementProperty::ChildCount, Type::Number, false),
        "children" => (
            ElementProperty::Children,
            Type::Array(Box::new(Type::Element), Access::Full),
            false,
        ),
        "offsetWidth" => (ElementProperty::OffsetWidth, Type::Number, false),
        "offsetHeight" => (ElementProperty::OffsetHeight, Type::Number, false),
        "offsetTop" => (ElementProperty::OffsetTop, Type::Number, false),
        "offsetLeft" => (ElementProperty::OffsetLeft, Type::Number, false),
        "clientWidth" => (ElementProperty::ClientWidth, Type::Number, false),
        "clientHeight" => (ElementProperty::ClientHeight, Type::Number, false),
        "scrollWidth" => (ElementProperty::ScrollWidth, Type::Number, false),
        "scrollHeight" => (ElementProperty::ScrollHeight, Type::Number, false),
        "scrollTop" => (ElementProperty::ScrollTop, Type::Number, false),
        "scrollLeft" => (ElementProperty::ScrollLeft, Type::Number, false),
        _ => return None,
    })
}

fn maybe_element() -> Type {
    Type::Nullable(Box::new(Type::Element), Nothing::Null)
}

impl Checker {
    pub(crate) fn element_property(
        &mut self,
        pos: Pos,
        element: typed::Expr,
        name: &str,
    ) -> Option<typed::Expr> {
        let (property, ty) = self.find_property(pos, &element.ty, name, "is not supported on")?;
        Some(dom(DomOp::Read(property), ty, vec![element]))
    }

    pub(crate) fn find_property(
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
        if property == ElementProperty::Parent {
            let help = "move an element with `appendChild`";
            return self.fail_with_help(pos, "`parentElement` cannot be assigned", help);
        }
        if property.is_read_only() {
            let message = format!("`{name}` cannot be assigned");
            return self.fail_with_help(pos, message, "it follows from the page: change the page");
        }
        if op != AssignOp::Set
            && matches!(
                property,
                ElementProperty::ScrollTop | ElementProperty::ScrollLeft
            )
        {
            let message = format!("`{name}` can only be assigned with `=`");
            let help = format!("write `e.{name} = e.{name} + n`");
            return self.fail_with_help(pos, message, &help);
        }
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

    /// `rect.width` and the like, all numbers.
    pub(crate) fn rect_property(
        &mut self,
        pos: Pos,
        rect: typed::Expr,
        name: &str,
    ) -> Option<typed::Expr> {
        let part = match name {
            "x" => RectPart::X,
            "y" => RectPart::Y,
            "width" => RectPart::Width,
            "height" => RectPart::Height,
            "top" => RectPart::Top,
            "right" => RectPart::Right,
            "bottom" => RectPart::Bottom,
            "left" => RectPart::Left,
            _ => {
                let message = format!("property `{name}` is not supported on `DOMRect`");
                let help =
                    "it has `x`, `y`, `width`, `height`, `top`, `right`, `bottom` and `left`";
                return self.fail_with_help(pos, message, help);
            }
        };
        Some(dom(DomOp::RectPart(part), Type::Number, vec![rect]))
    }

    /// `event.key`
    pub(crate) fn event_property(
        &mut self,
        pos: Pos,
        event: typed::Expr,
        name: &str,
    ) -> Option<typed::Expr> {
        let flag = match name {
            "key" => return Some(dom(DomOp::Key, Type::String, vec![event])),
            "shiftKey" => KeyFlag::Shift,
            "ctrlKey" => KeyFlag::Ctrl,
            "altKey" => KeyFlag::Alt,
            "metaKey" => KeyFlag::Meta,
            "repeat" => KeyFlag::Repeat,
            _ => {
                let message = format!("property `{name}` is not supported on `KeyboardEvent`");
                let help = "it has `key`, `shiftKey`, `ctrlKey`, `altKey`, `metaKey` and `repeat`";
                return self.fail_with_help(pos, message, help);
            }
        };
        Some(dom(DomOp::KeyFlag(flag), Type::Boolean, vec![event]))
    }
}
