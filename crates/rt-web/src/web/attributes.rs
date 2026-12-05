//! Attributes, `className` and `id`.

use super::__tsrs_attribute;
use super::__tsrs_disabled;
use super::__tsrs_hidden;
use super::__tsrs_remove_attribute;
use super::__tsrs_set_attribute;
use super::__tsrs_set_disabled;
use super::__tsrs_set_hidden;
use super::HTMLElement;
use super::call_out;
use super::flush;
use super::str_from_js;
use super::str_to_js;
use crate::__rt::Str;

impl HTMLElement {
    /// `element.getAttribute(name)`
    pub fn get_attribute(&self, name: &Str) -> Option<Str> {
        __tsrs_attribute(&self.node, str_to_js(name)).map(str_from_js)
    }

    /// `element.setAttribute(name, value)`
    #[track_caller]
    pub fn set_attribute(&self, name: &Str, value: Str) {
        flush();
        let (name, value) = (str_to_js(name), str_to_js(&value));
        call_out(|| __tsrs_set_attribute(&self.node, name, value));
    }

    /// `element.removeAttribute(name)`
    #[track_caller]
    pub fn remove_attribute(&self, name: &Str) {
        flush();
        let name = str_to_js(name);
        call_out(|| __tsrs_remove_attribute(&self.node, name));
    }

    /// `element.className`, which is the `class` attribute.
    pub fn class_name(&self) -> Str {
        self.get_attribute(&Str::new("class"))
            .unwrap_or_else(|| Str::new(""))
    }

    #[track_caller]
    pub fn set_class_name(&self, value: Str) {
        self.set_attribute(&Str::new("class"), value);
    }

    /// `element.id`, which is the `id` attribute.
    pub fn id(&self) -> Str {
        self.get_attribute(&Str::new("id"))
            .unwrap_or_else(|| Str::new(""))
    }

    #[track_caller]
    pub fn set_id(&self, value: Str) {
        self.set_attribute(&Str::new("id"), value);
    }

    /// `element.disabled`
    pub fn disabled(&self) -> bool {
        __tsrs_disabled(&self.node)
    }

    /// Disabling the element that has the focus can run its `blur` listeners.
    #[track_caller]
    pub fn set_disabled(&self, flag: bool) {
        flush();
        call_out(|| __tsrs_set_disabled(&self.node, flag));
    }

    /// `element.hidden`
    pub fn hidden(&self) -> bool {
        __tsrs_hidden(&self.node)
    }

    #[track_caller]
    pub fn set_hidden(&self, flag: bool) {
        flush();
        call_out(|| __tsrs_set_hidden(&self.node, flag));
    }
}
