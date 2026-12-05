//! One method call for each operation on the page.

use crate::dom::event_name;
use crate::dom::flag_name;
use crate::dom::methods;
use crate::dom::rect_part_name;
use crate::generator::Generator;
use crate::needs::Need;
use tsrs_checker::typed::{
    Adding, DomOp, ElementProperty, EventKind, Expr, ExprKind, StorageAction, Type,
};

impl Generator {
    pub(crate) fn dom(&mut self, op: DomOp, args: &[Expr]) -> String {
        match (op, args) {
            (DomOp::Storage { action, session }, args) => {
                let arguments: Vec<String> = args.iter().map(|arg| self.lent(arg)).collect();
                let name = match action {
                    StorageAction::Get => "storage_get",
                    StorageAction::Set => "storage_set",
                    StorageAction::Remove => "storage_remove",
                    StorageAction::Clear => "storage_clear",
                };
                let mut all = vec![session.to_string()];
                all.extend(arguments);
                format!("__web::{name}({})", all.join(", "))
            }
            (DomOp::GetElementById, [id]) => {
                format!("__web::get_element_by_id(&{})", self.borrowed(id))
            }
            (DomOp::CreateElement, [tag]) => {
                format!("__web::create_element(&{})", self.borrowed(tag))
            }
            (DomOp::QuerySelector { input, all, .. }, args) => self.query_text(input, all, args),
            (DomOp::Closest { input }, [element, selector]) => {
                let name = if input { "closest_input" } else { "closest" };
                let element = self.borrowed(element);
                format!("{element}.{name}({})", self.lent(selector))
            }
            (DomOp::AsInput, [element]) => {
                let value = self.expression(element);
                match element.ty {
                    // A `match`, not `map`, keeps the line for a stop.
                    Type::Nullable(..) => format!(
                        "match {value} {{ Some(__found) => Some(__web::as_input(__found)), \
                         None => None }}"
                    ),
                    _ => format!("__web::as_input({value})"),
                }
            }
            (DomOp::Matches, [element, selector]) => {
                let element = self.borrowed(element);
                format!("{element}.matches({})", self.lent(selector))
            }
            (DomOp::SetTimer { repeats }, args) => self.set_timer_text(repeats, args),
            (DomOp::ClearTimer { repeats }, [id]) => {
                let name = if repeats {
                    "clear_interval"
                } else {
                    "clear_timeout"
                };
                format!("__web::{name}({})", self.whole(id))
            }
            (DomOp::PreventDefault, [event]) => {
                format!("{}.prevent_default()", self.borrowed(event))
            }
            (DomOp::ClassAdd | DomOp::ClassRemove | DomOp::ClassToggle, _)
            | (DomOp::ClassContains | DomOp::StyleRead | DomOp::StyleWrite, _)
            | (DomOp::StyleSetProperty | DomOp::StyleGetProperty, _)
            | (DomOp::StyleRemoveProperty, _) => self.part_text(op, args),
            (DomOp::AppendChild, [parent, child]) => {
                let parent = self.borrowed(parent);
                format!("{parent}.append_child(&{})", self.borrowed(child))
            }
            (DomOp::Clone, [element, deep]) => {
                format!(
                    "{}.clone_node({})",
                    self.borrowed(element),
                    self.expression(deep)
                )
            }
            (DomOp::Body, []) => "__web::body()".to_string(),
            (DomOp::Children(adding), [parent, children @ ..]) => {
                let name = match adding {
                    Adding::Append => "append_children",
                    Adding::Prepend => "prepend_children",
                    Adding::Replace => "replace_children",
                    Adding::After => "after_children",
                    Adding::Before => "before_children",
                };
                let children: Vec<String> = children
                    .iter()
                    .map(|child| format!("&{}", self.borrowed(child)))
                    .collect();
                format!(
                    "{}.{name}(&[{}])",
                    self.borrowed(parent),
                    children.join(", ")
                )
            }
            (DomOp::ScrollIntoView, [element]) => {
                format!("{}.scroll_into_view()", self.borrowed(element))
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
            (DomOp::InsertHtml, [element, place, html]) => {
                let element = self.borrowed(element);
                let place = self.borrowed(place);
                let html = self.expression(html);
                format!("{element}.insert_html(&{place}, {html})")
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
                let held = self.held_elements(listener);
                let element = self.borrowed(element);
                if let (ExprKind::Arrow(arrow), false) = (&listener.kind, held.is_empty()) {
                    self.weak_arrow = Some((arrow.id, held.clone()));
                }
                let listener = self.expression(listener);
                let call = |target: &str| {
                    if with_event && event == EventKind::Submit {
                        format!("{target}.on_submit({listener})")
                    } else if with_event {
                        format!("{target}.on_{}({listener})", event_name(event))
                    } else {
                        format!("{target}.on(\"{}\", {listener})", event_name(event))
                    }
                };
                if held.is_empty() {
                    return call(&element);
                }
                // The element with the listener keeps the elements that the
                // closure holds weakly, where JavaScript can see them.
                let keeps: String = held
                    .iter()
                    .map(|name| format!(" __target.keep(&{name});"))
                    .collect();
                format!(
                    "{{ let __target = &{element}; {};{keeps} }}",
                    call("__target")
                )
            }
            (DomOp::Key, [event]) => format!("{}.key()", self.borrowed(event)),
            (DomOp::BoundingRect, [element]) => {
                format!("{}.bounding_rect()", self.borrowed(element))
            }
            (DomOp::RectPart(part), [rect]) => {
                format!("{}.{}()", self.borrowed(rect), rect_part_name(part))
            }
            (DomOp::KeyFlag(flag), [event]) => {
                format!("{}.{}()", self.borrowed(event), flag_name(flag))
            }
            (DomOp::Focus, [element]) => format!("{}.focus()", self.borrowed(element)),
            (DomOp::Blur, [element]) => format!("{}.blur()", self.borrowed(element)),
            _ => unreachable!("the checker gives each operation its arguments"),
        }
    }

    /// `element.property += value`. As in JS, the element is found once, and the
    /// property is read before `value` is worked out.
    pub(crate) fn append_property(
        &mut self,
        property: ElementProperty,
        element: &Expr,
        value: &Expr,
    ) -> String {
        self.need(Need::Str);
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

impl Generator {
    /// The elements that a listener written out as an arrow function takes from
    /// around it: they are held weakly. Only variables that nothing assigns to.
    fn held_elements(&self, listener: &Expr) -> Vec<String> {
        let ExprKind::Arrow(arrow) = &listener.kind else {
            return Vec::new();
        };
        arrow
            .captures
            .iter()
            .filter(|capture| matches!(capture.ty, Type::Element | Type::Input) && !capture.shared)
            .map(|capture| crate::names::rust_name(&capture.name))
            .collect()
    }
}
