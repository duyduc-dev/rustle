//! The runtime's names for properties and events.

use tsrs_checker::typed::{ElementProperty, EventKind};

/// The runtime's methods that read and write a property.
pub(crate) fn methods(property: ElementProperty) -> (&'static str, &'static str) {
    match property {
        ElementProperty::TextContent => ("text_content", "set_text_content"),
        ElementProperty::ClassName => ("class_name", "set_class_name"),
        ElementProperty::Id => ("id", "set_id"),
        ElementProperty::Value => ("value", "set_value"),
        ElementProperty::Checked => ("checked", "set_checked"),
        // The checker allows no assignment.
        ElementProperty::Parent => ("parent_element", ""),
    }
}

pub(crate) fn event_name(event: EventKind) -> &'static str {
    match event {
        EventKind::Click => "click",
        EventKind::Input => "input",
        EventKind::Change => "change",
        EventKind::Keydown => "keydown",
        EventKind::Submit => "submit",
    }
}
