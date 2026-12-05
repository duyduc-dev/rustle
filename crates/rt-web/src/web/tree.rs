//! Putting elements into the page and taking them out.

use super::__tsrs_after;
use super::__tsrs_append;
use super::__tsrs_before;
use super::__tsrs_clone;
use super::__tsrs_prepend;
use super::__tsrs_remove;
use super::__tsrs_replace_children;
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

    /// `parent.append(a, b)`: the elements go last, in order, and one that is in the
    /// page already moves.
    #[track_caller]
    pub fn append_children(&self, children: &[&HTMLElement]) {
        flush();
        let nodes = nodes_of(children);
        call_out(|| __tsrs_append(&self.node, &nodes));
    }

    /// `parent.prepend(a, b)`: the elements go first, in order.
    #[track_caller]
    pub fn prepend_children(&self, children: &[&HTMLElement]) {
        flush();
        let nodes = nodes_of(children);
        call_out(|| __tsrs_prepend(&self.node, &nodes));
    }

    /// `parent.replaceChildren(a, b)`: only these are inside afterwards.
    #[track_caller]
    pub fn replace_children(&self, children: &[&HTMLElement]) {
        flush();
        let nodes = nodes_of(children);
        call_out(|| __tsrs_replace_children(&self.node, &nodes));
    }

    /// `element.after(a, b)`: the elements go next to this one, after it. Nothing
    /// happens to an element that has no parent.
    #[track_caller]
    pub fn after_children(&self, children: &[&HTMLElement]) {
        flush();
        let nodes = nodes_of(children);
        call_out(|| __tsrs_after(&self.node, &nodes));
    }

    /// `element.before(a, b)`: the elements go in front of this one.
    #[track_caller]
    pub fn before_children(&self, children: &[&HTMLElement]) {
        flush();
        let nodes = nodes_of(children);
        call_out(|| __tsrs_before(&self.node, &nodes));
    }

    /// `element.cloneNode(deep)`: a copy that is in no page. It has no listeners.
    #[track_caller]
    pub fn clone_node(&self, deep: bool) -> HTMLElement {
        flush();
        HTMLElement::new(call_out(|| __tsrs_clone(&self.node, deep)))
    }

    /// `element.remove()`
    #[track_caller]
    pub fn remove(&self) {
        flush();
        // Removing the element that has the focus can run listeners at once.
        call_out(|| __tsrs_remove(&self.node));
    }
}

/// The elements as a JavaScript array.
fn nodes_of(children: &[&HTMLElement]) -> js_sys::Array {
    children.iter().map(|child| (*child.node).clone()).collect()
}
