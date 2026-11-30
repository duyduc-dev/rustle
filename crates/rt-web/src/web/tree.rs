//! Putting elements into the page and taking them out.

use super::__tsrs_remove;
use super::HTMLElement;
use super::call_out;
use super::flush;

impl HTMLElement {
    /// `parent.appendChild(child)`
    #[track_caller]
    pub fn append_child(&self, child: &HTMLElement) {
        flush();
        call_out(|| self.node.append_child(&child.node));
    }

    /// `element.remove()`
    #[track_caller]
    pub fn remove(&self) {
        flush();
        // Removing the element that has the focus can run listeners at once.
        call_out(|| __tsrs_remove(&self.node));
    }
}
