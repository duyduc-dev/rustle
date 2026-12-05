//! Operations on the page.

/// Something done to the page. The first three start from `document`; the checker
/// finds the others, which are about an element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DomOp {
    GetElementById,
    CreateElement,
    /// `document.body`
    Body,
    /// `element.getBoundingClientRect()`
    BoundingRect,
    /// `rect.width` and the like.
    RectPart(RectPart),
    /// `localStorage.getItem(k)`, `setItem(k, v)`, `removeItem(k)` or `clear()`;
    /// `sessionStorage` when `session`.
    Storage {
        action: StorageAction,
        session: bool,
    },
    /// `element.insertAdjacentHTML(where, html)`
    InsertHtml,
    /// `element.cloneNode(deep)`: a copy that is in no page, without its listeners.
    Clone,
    /// `element.append(...)`, `prepend(...)`, or `replaceChildren(...)`: the element, then
    /// the elements.
    Children(Adding),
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
    /// `element as HTMLInputElement`, which stops if it is none.
    AsInput,
    /// `element.matches(selector)`
    Matches,
    /// `element.focus()`
    Focus,
    /// `element.blur()`
    Blur,
    /// `event.shiftKey` and the like.
    KeyFlag(KeyFlag),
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

/// A number of a `DOMRect`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RectPart {
    X,
    Y,
    Width,
    Height,
    Top,
    Right,
    Bottom,
    Left,
}

/// What is done to `localStorage` or `sessionStorage`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StorageAction {
    Get,
    Set,
    Remove,
    Clear,
}

/// Where `append`, `prepend` and `replaceChildren` put the elements.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Adding {
    Append,
    Prepend,
    Replace,
    /// `element.after(...)`: next to the element, not inside it.
    After,
    Before,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ElementProperty {
    TextContent,
    /// The page inside, as HTML text.
    InnerHtml,
    ClassName,
    Id,
    /// `disabled` and `hidden`, which `tsc` allows on the elements that have them.
    Disabled,
    Hidden,
    /// Of an input.
    Value,
    /// Of an input.
    Checked,
    /// `parentElement`, which can only be read.
    Parent,
    /// `firstElementChild`, `lastElementChild`, `nextElementSibling` and
    /// `previousElementSibling`: the element or none. Read only.
    FirstChild,
    LastChild,
    NextSibling,
    PreviousSibling,
    /// `childElementCount`, read only.
    ChildCount,
    /// `children`, as an array of the elements at the time. Read only.
    Children,
    /// Sizes and places that the page lays out, as numbers. Read only.
    OffsetWidth,
    OffsetHeight,
    OffsetTop,
    OffsetLeft,
    ClientWidth,
    ClientHeight,
    ScrollWidth,
    ScrollHeight,
    ScrollTop,
    ScrollLeft,
}

impl ElementProperty {
    /// Can it only be read?
    pub fn is_read_only(self) -> bool {
        matches!(
            self,
            ElementProperty::Parent
                | ElementProperty::FirstChild
                | ElementProperty::LastChild
                | ElementProperty::NextSibling
                | ElementProperty::PreviousSibling
                | ElementProperty::ChildCount
                | ElementProperty::Children
                | ElementProperty::OffsetWidth
                | ElementProperty::OffsetHeight
                | ElementProperty::OffsetTop
                | ElementProperty::OffsetLeft
                | ElementProperty::ClientWidth
                | ElementProperty::ClientHeight
                | ElementProperty::ScrollWidth
                | ElementProperty::ScrollHeight
                | ElementProperty::ScrollTop
                | ElementProperty::ScrollLeft
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventKind {
    Click,
    Input,
    Change,
    Keydown,
    Keyup,
    Submit,
    Dblclick,
    Focus,
    Blur,
    Mouseenter,
    Mouseleave,
}

/// A property of a `KeyboardEvent` that is a `boolean`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KeyFlag {
    Shift,
    Ctrl,
    Alt,
    Meta,
    Repeat,
}
