//! What an input holds.

use super::__tsrs_checked;
use super::__tsrs_set_checked;
use super::__tsrs_set_value;
use super::__tsrs_value;
use super::HTMLElement;
use super::call_out;
use super::str_from_js;
use super::str_to_js;
use crate::__rt::Str;

// The checker allows these on an `HTMLInputElement` only.
impl HTMLElement {
    // The checker allows the next four on an `HTMLInputElement` only.

    /// `input.value`
    pub fn value(&self) -> Str {
        str_from_js(__tsrs_value(&self.node))
    }

    #[track_caller]
    pub fn set_value(&self, value: Str) {
        let value = str_to_js(&value);
        // A file input refuses any value but "".
        call_out(|| __tsrs_set_value(&self.node, value));
    }

    /// `input.checked`
    pub fn checked(&self) -> bool {
        __tsrs_checked(&self.node)
    }

    pub fn set_checked(&self, checked: bool) {
        __tsrs_set_checked(&self.node, checked);
    }
}
