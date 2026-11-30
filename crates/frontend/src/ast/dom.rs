//! Operations on the page.

/// Something done to the page. The first three start from `document`; the checker
/// finds the others, which are about an element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DomOp {
    GetElementById,
    CreateElement,
    /// `querySelector`, or `querySelectorAll` when `all`, on `document` or on an
    /// element when `within`. `input` is set when what is found must be an
    /// `<input>`.
    QuerySelector {
        within: bool,
        input: bool,
        all: bool,
    },
    /// `element.closest(selector)`. `input` is set when what is found must be an
    /// `<input>`.
    Closest {
        input: bool,
    },
    /// `element.matches(selector)`
    Matches,
    /// `element.classList.add(...)`
    ClassAdd,
    ClassRemove,
    ClassToggle,
    ClassContains,
    /// `element.style.setProperty(name, value)`
    StyleSetProperty,
    StyleGetProperty,
    StyleRemoveProperty,
    /// `element.style.color`, with the name as an argument.
    StyleRead,
    /// `element.style.color = value`
    StyleWrite,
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
    /// `event.preventDefault()`
    PreventDefault,
    /// `setTimeout(callback, ms)`, or `setInterval` when `repeats`.
    SetTimer {
        repeats: bool,
    },
    /// `clearTimeout(id)`, or `clearInterval` when `repeats`.
    ClearTimer {
        repeats: bool,
    },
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
    /// `parentElement`, which can only be read.
    Parent,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventKind {
    Click,
    Input,
    Change,
    Keydown,
    Submit,
}
