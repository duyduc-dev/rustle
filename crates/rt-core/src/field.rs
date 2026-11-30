//! `Field`, a value that can be changed through a shared handle.

use super::Str;
use std::cell::RefCell;

/// A changeable field of an object, for values that cannot go in a `Cell`.
///
/// Like `Cell`, it hands out copies and never a borrow, so reading and writing a
/// field cannot get in each other's way.
pub struct Field<T> {
    pub(crate) value: RefCell<T>,
}

impl<T: Clone> Field<T> {
    pub fn new(value: T) -> Field<T> {
        Field {
            value: RefCell::new(value),
        }
    }

    /// `object.field`. Cloning a string, array or object copies only a handle.
    pub fn get(&self) -> T {
        self.value.borrow().clone()
    }

    /// `object.field = value`
    pub fn set(&self, value: T) {
        // The old value is dropped after the borrow has ended.
        let old = self.value.replace(value);
        drop(old);
    }

    /// Moves the value out, leaving an empty one (`None` or `[]`). Used while an
    /// object is being freed.
    pub fn take(&mut self) -> T
    where
        T: Default,
    {
        std::mem::take(self.value.get_mut())
    }
}

impl Field<Str> {
    /// `s += added` on a string kept in a cell. Taking the text out first lets it
    /// grow in place instead of being copied.
    pub fn append(&self, added: Str) {
        // The placeholder is one character, which needs no memory allocation.
        let mut text = self.value.replace(Str::one(0));
        text.append(added);
        self.value.replace(text);
    }
}
