//! Operations on the page.

/// Something done to the page. The first two start from `document`; the checker
/// finds the others, which are about an element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DomOp {
    GetElementById,
    CreateElement,
    /// `parent.appendChild(child)`
    AppendChild,
    /// `element.remove()`
    Remove,
    GetAttribute,
    SetAttribute,
    RemoveAttribute,
    /// `element.property`
    Read(ElementProperty),
    /// `element.property = value`
    Write(ElementProperty),
    /// `element.property += value`
    Append(ElementProperty),
    /// `element.addEventListener(event, listener)`. `with_event` is set when the
    /// listener receives the event.
    Listen {
        event: EventKind,
        with_event: bool,
    },
    /// `event.key`
    Key,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ElementProperty {
    TextContent,
    ClassName,
    Id,
    /// Of an input.
    Value,
    /// Of an input.
    Checked,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventKind {
    Click,
    Input,
    Change,
    Keydown,
}
