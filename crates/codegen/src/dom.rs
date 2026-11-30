//! Calls into the browser runtime, `__web`.

use tsrs_checker::typed::{DomOp, ElementProperty, EventKind, Expr, ExprKind};

use crate::Generator;

/// The runtime's methods that read and write a property.
fn methods(property: ElementProperty) -> (&'static str, &'static str) {
    match property {
        ElementProperty::TextContent => ("text_content", "set_text_content"),
        ElementProperty::ClassName => ("class_name", "set_class_name"),
        ElementProperty::Id => ("id", "set_id"),
        ElementProperty::Value => ("value", "set_value"),
        ElementProperty::Checked => ("checked", "set_checked"),
    }
}

fn event_name(event: EventKind) -> &'static str {
    match event {
        EventKind::Click => "click",
        EventKind::Input => "input",
        EventKind::Change => "change",
        EventKind::Keydown => "keydown",
    }
}

impl Generator {
    pub(crate) fn dom(&mut self, op: DomOp, args: &[Expr]) -> String {
        match (op, args) {
            (DomOp::GetElementById, [id]) => {
                format!("__web::get_element_by_id(&{})", self.borrowed(id))
            }
            (DomOp::CreateElement, [tag]) => {
                format!("__web::create_element(&{})", self.borrowed(tag))
            }
            (DomOp::AppendChild, [parent, child]) => {
                let parent = self.borrowed(parent);
                format!("{parent}.append_child(&{})", self.borrowed(child))
            }
            (DomOp::Remove, [element]) => format!("{}.remove()", self.borrowed(element)),
            (DomOp::GetAttribute, [element, name]) => {
                let element = self.borrowed(element);
                format!("{element}.get_attribute(&{})", self.borrowed(name))
            }
            (DomOp::SetAttribute, [element, name, value]) => {
                let element = self.borrowed(element);
                let name = self.borrowed(name);
                let value = self.expression(value);
                format!("{element}.set_attribute(&{name}, {value})")
            }
            (DomOp::RemoveAttribute, [element, name]) => {
                let element = self.borrowed(element);
                format!("{element}.remove_attribute(&{})", self.borrowed(name))
            }
            (DomOp::Read(property), [element]) => {
                format!("{}.{}()", self.borrowed(element), methods(property).0)
            }
            (DomOp::Write(property), [element, value]) => {
                let element = self.borrowed(element);
                let value = self.expression(value);
                format!("{element}.{}({value})", methods(property).1)
            }
            (DomOp::Append(property), [element, value]) => {
                self.append_property(property, element, value)
            }
            (DomOp::Listen { event, with_event }, [element, listener]) => {
                let element = self.borrowed(element);
                let listener = self.expression(listener);
                if with_event {
                    format!("{element}.on_keydown({listener})")
                } else {
                    format!("{element}.on(\"{}\", {listener})", event_name(event))
                }
            }
            (DomOp::Key, [event]) => format!("{}.key()", self.borrowed(event)),
            _ => unreachable!("the checker gives each operation its arguments"),
        }
    }

    /// `element.property += value`. As in JS, the element is found once, and the
    /// property is read before `value` is worked out.
    fn append_property(
        &mut self,
        property: ElementProperty,
        element: &Expr,
        value: &Expr,
    ) -> String {
        self.uses_str = true;
        let (read, write) = methods(property);
        let simple = matches!(element.kind, ExprKind::Variable(_));
        // A name of its own must own the element: a borrowed one might come from
        // a temporary value that is gone by the next line.
        let target = if simple {
            self.borrowed(element)
        } else {
            self.expression(element)
        };
        let name = if simple { target.as_str() } else { "__element" };
        let value = self.borrowed(value);
        let line = format!("{name}.{write}(Str::concat(&[&{name}.{read}(), &{value}]))");
        if simple {
            line
        } else {
            format!("{{\n    let __element = {target};\n    {line};\n}}")
        }
    }
}
