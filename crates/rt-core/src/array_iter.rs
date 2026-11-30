//! `for ... of` over an array.

use super::Array;

/// Walks an array the way JS does: by position, looking at the current length each
/// time, so items added during the loop are visited too.
pub struct ArrayIter<T> {
    pub(crate) array: Array<T>,
    pub(crate) next: usize,
}

// Implementing the `Iterator` trait is what makes `for x in ...` work.
impl<T: Clone> Iterator for ArrayIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        let item = self.array.items.borrow().get(self.next).cloned();
        self.next += 1;
        item
    }
}

impl<T: Clone> Array<T> {
    /// `for (const item of a)`
    pub fn iter(&self) -> ArrayIter<T> {
        ArrayIter {
            array: self.clone(),
            next: 0,
        }
    }
}
