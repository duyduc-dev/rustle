//! The assignment to `textContent` that is not yet written to the page.

use super::__tsrs_set_text;
use super::HTMLElement;
use super::call_out;
use super::str_to_js;
use crate::__rt::Str;
use std::cell::Cell;

thread_local! {
    /// A `textContent` that has been assigned but not yet written to the page.
    pub(super) static PENDING: Cell<Option<(HTMLElement, Str)>> = const { Cell::new(None) };
    /// True once the program listens for an event that changing the page can
    /// cause at once.
    pub(super) static WATCHING: Cell<bool> = const { Cell::new(false) };
}

/// Writes the assignment that is waiting, if there is one.
pub fn flush() {
    if let Some((element, text)) = PENDING.take() {
        // Replacing an element's content can run code of custom elements.
        let text = str_to_js(&text);
        call_out(|| __tsrs_set_text(&element.node, text));
    }
}
