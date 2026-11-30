//! `textContent`.

use super::__tsrs_has_elements;
use super::__tsrs_set_text;
use super::__tsrs_text;
use super::HTMLElement;
use super::PENDING;
use super::WATCHING;
use super::call_out;
use super::flush;
use super::str_from_js;
use super::str_to_js;
use crate::__rt::Str;
use std::rc::Rc;

impl HTMLElement {
    /// `element.textContent`
    pub fn text_content(&self) -> Str {
        if let Some((element, text)) = PENDING.take() {
            // Not written yet, but this is what the element holds now.
            if Rc::ptr_eq(&element.node, &self.node) {
                let found = text.clone();
                PENDING.set(Some((element, text)));
                return found;
            }
            PENDING.set(Some((element, text)));
            flush();
        }
        str_from_js(__tsrs_text(&self.node))
    }

    /// `element.textContent = text`
    ///
    /// The page is written later: when something else needs the page, or when the
    /// call ends. Assigning the same element many times in a row writes once.
    ///
    /// Removing the element that has the focus runs its `blur` and `change`
    /// listeners at once. So where there are such listeners, and elements to
    /// remove, the page is written now.
    #[track_caller]
    pub fn set_text_content(&self, text: Str) {
        if let Some((element, earlier)) = PENDING.take() {
            if Rc::ptr_eq(&element.node, &self.node) {
                // It was found fit to be written later, and nothing has touched
                // the page since.
                PENDING.set(Some((element, text)));
                return;
            }
            PENDING.set(Some((element, earlier)));
            flush();
        }
        if WATCHING.get() && __tsrs_has_elements(&self.node) {
            let text = str_to_js(&text);
            call_out(|| __tsrs_set_text(&self.node, text));
            return;
        }
        PENDING.set(Some((self.clone(), text)));
    }
}
