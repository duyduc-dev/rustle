//! `document`.

use super::HTMLElement;
use super::call_out;
use super::flush;
use crate::__rt::Str;

thread_local! {
    pub(super) static DOCUMENT: web_sys::Document = web_sys::window()
        .and_then(|window| window.document())
        .expect("tsrs DOM code needs a browser page");
}

/// `document.getElementById(id)`
pub fn get_element_by_id(id: &Str) -> Option<HTMLElement> {
    flush();
    let id = String::from_utf16_lossy(id.units());
    let found = DOCUMENT.with(|document| document.get_element_by_id(&id));
    found.map(HTMLElement::new)
}

/// `document.createElement(tag)`
// `track_caller` makes a stop here report the line that called this function.
#[track_caller]
pub fn create_element(tag: &Str) -> HTMLElement {
    let tag = String::from_utf16_lossy(tag.units());
    flush();
    let created = call_out(|| DOCUMENT.with(|document| document.create_element(&tag)));
    HTMLElement::new(created)
}

/// `document.body`
pub fn body() -> HTMLElement {
    flush();
    let found = DOCUMENT.with(|document| document.query_selector("body").ok().flatten());
    HTMLElement::new(found.expect("the page has a body"))
}
