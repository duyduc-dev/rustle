//! `textContent`.

use super::__tsrs_text;
use super::HTMLElement;
use super::PENDING;
use super::flush;
use super::str_from_js;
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
    pub fn set_text_content(&self, text: Str) {
        if let Some((element, earlier)) = PENDING.take()
            && !Rc::ptr_eq(&element.node, &self.node)
        {
            PENDING.set(Some((element, earlier)));
            flush();
        }
        PENDING.set(Some((self.clone(), text)));
    }
}
