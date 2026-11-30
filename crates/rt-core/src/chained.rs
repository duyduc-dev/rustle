//! `Chained`, a field that leads on to more objects.

use super::release;
use std::cell::RefCell;

/// A field holding a union of objects through which its own object can be
/// reached again, such as the rest of a list. It is read and written like
/// `Field`, but frees what it holds through `release`, so that long chains do not
/// overflow the stack.
// The `Option` is only ever empty while the value is being freed.
pub struct Chained<T: 'static> {
    pub(crate) value: RefCell<Option<T>>,
}

impl<T: 'static> Drop for Chained<T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.get_mut().take() {
            release(value);
        }
    }
}

impl<T: Clone + 'static> Chained<T> {
    pub fn new(value: T) -> Chained<T> {
        Chained {
            value: RefCell::new(Some(value)),
        }
    }

    pub fn get(&self) -> T {
        let value = self.value.borrow();
        value.as_ref().expect("present until dropped").clone()
    }

    pub fn set(&self, value: T) {
        // The old value is freed after the borrow has ended.
        let _old = self.value.replace(Some(value));
    }
}
