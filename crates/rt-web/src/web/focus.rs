//! `focus` and `blur`.

use super::__tsrs_blur;
use super::__tsrs_focus;
use super::HTMLElement;
use super::call_out;
use super::flush;

impl HTMLElement {
    /// `element.focus()`, which runs `focus` and `blur` listeners at once.
    #[track_caller]
    pub fn focus(&self) {
        flush();
        call_out(|| __tsrs_focus(&self.node));
    }

    /// `element.blur()`
    #[track_caller]
    pub fn blur(&self) {
        flush();
        call_out(|| __tsrs_blur(&self.node));
    }
}
