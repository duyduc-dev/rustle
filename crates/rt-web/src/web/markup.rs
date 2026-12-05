//! `innerHTML` and `insertAdjacentHTML`.

use super::__tsrs_html;
use super::__tsrs_insert_html;
use super::__tsrs_set_html;
use super::HTMLElement;
use super::call_out;
use super::flush;
use super::str_from_js;
use super::str_to_js;
use crate::__rt::Str;

impl HTMLElement {
    /// `element.innerHTML`. Text that is waiting to be written is part of it.
    pub fn inner_html(&self) -> Str {
        flush();
        str_from_js(__tsrs_html(&self.node))
    }

    /// `element.innerHTML = html`. The elements inside are replaced, which may run
    /// the listeners and custom elements of those that go, so it is a call out.
    #[track_caller]
    pub fn set_inner_html(&self, html: Str) {
        flush();
        let html = str_to_js(&html);
        call_out(|| __tsrs_set_html(&self.node, html));
    }

    /// `element.insertAdjacentHTML(place, html)`. A place that is not one of the
    /// four stops the program, as JS throws. Like `innerHTML`, it is a call out.
    #[track_caller]
    pub fn insert_html(&self, place: &Str, html: Str) {
        flush();
        let (place, html) = (str_to_js(place), str_to_js(&html));
        call_out(|| __tsrs_insert_html(&self.node, place, html));
    }
}
