//! What passing an array to JavaScript needs to know about it.

use super::Array;
use std::rc::Rc;

impl<T: Clone> Array<T> {
    /// A copy of the items as they are now.
    pub fn to_vec(&self) -> Vec<T> {
        self.items.borrow().clone()
    }

    /// How many handles there are to these items.
    pub fn handles(&self) -> usize {
        Rc::strong_count(&self.items)
    }

    /// Are both handles to the same items, as `a === b` asks in JS?
    pub fn shares_with(&self, other: &Array<T>) -> bool {
        Rc::ptr_eq(&self.items, &other.items)
    }
}
