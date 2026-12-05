//! The runtime's names for properties and events.

use tsrs_checker::typed::{ElementProperty, EventKind, KeyFlag, RectPart};

/// The runtime's methods that read and write a property.
pub(crate) fn methods(property: ElementProperty) -> (&'static str, &'static str) {
    match property {
        ElementProperty::TextContent => ("text_content", "set_text_content"),
        ElementProperty::InnerHtml => ("inner_html", "set_inner_html"),
        ElementProperty::ClassName => ("class_name", "set_class_name"),
        ElementProperty::Id => ("id", "set_id"),
        ElementProperty::Disabled => ("disabled", "set_disabled"),
        ElementProperty::Hidden => ("hidden", "set_hidden"),
        ElementProperty::Value => ("value", "set_value"),
        ElementProperty::Checked => ("checked", "set_checked"),
        // The checker allows no assignment.
        ElementProperty::Parent => ("parent_element", ""),
        ElementProperty::FirstChild => ("first_element_child", ""),
        ElementProperty::LastChild => ("last_element_child", ""),
        ElementProperty::NextSibling => ("next_element_sibling", ""),
        ElementProperty::PreviousSibling => ("previous_element_sibling", ""),
        ElementProperty::ChildCount => ("child_element_count", ""),
        ElementProperty::Children => ("children", ""),
        ElementProperty::OffsetWidth => ("offset_width", ""),
        ElementProperty::OffsetHeight => ("offset_height", ""),
        ElementProperty::OffsetTop => ("offset_top", ""),
        ElementProperty::OffsetLeft => ("offset_left", ""),
        ElementProperty::ClientWidth => ("client_width", ""),
        ElementProperty::ClientHeight => ("client_height", ""),
        ElementProperty::ScrollWidth => ("scroll_width", ""),
        ElementProperty::ScrollHeight => ("scroll_height", ""),
        ElementProperty::ScrollTop => ("scroll_top", "set_scroll_top"),
        ElementProperty::ScrollLeft => ("scroll_left", "set_scroll_left"),
    }
}

pub(crate) fn event_name(event: EventKind) -> &'static str {
    match event {
        EventKind::Click => "click",
        EventKind::Input => "input",
        EventKind::Change => "change",
        EventKind::Keydown => "keydown",
        EventKind::Keyup => "keyup",
        EventKind::Submit => "submit",
        EventKind::Dblclick => "dblclick",
        EventKind::Focus => "focus",
        EventKind::Blur => "blur",
        EventKind::Mouseenter => "mouseenter",
        EventKind::Mouseleave => "mouseleave",
    }
}

/// The runtime's method for a `boolean` of a keyboard event.
pub(crate) fn rect_part_name(part: RectPart) -> &'static str {
    match part {
        RectPart::X => "x",
        RectPart::Y => "y",
        RectPart::Width => "width",
        RectPart::Height => "height",
        RectPart::Top => "top",
        RectPart::Right => "right",
        RectPart::Bottom => "bottom",
        RectPart::Left => "left",
    }
}

pub(crate) fn flag_name(flag: KeyFlag) -> &'static str {
    match flag {
        KeyFlag::Shift => "shift_key",
        KeyFlag::Ctrl => "ctrl_key",
        KeyFlag::Alt => "alt_key",
        KeyFlag::Meta => "meta_key",
        KeyFlag::Repeat => "repeat",
    }
}
