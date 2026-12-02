//! What passing an array to JavaScript needs to know about it.

use super::Array;
use std::rc::Rc;

impl<T: Clone> Array<T> {
    /// Hands the items to `read`, without copying them. They cannot be changed
    /// until it returns.
    // `FnOnce(&[T]) -> R` is the type of a function that is called once, with the
    // items, and `R` is whatever it returns.
    pub fn with_items<R>(&self, read: impl FnOnce(&[T]) -> R) -> R {
        read(&self.items.borrow())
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
