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
    /// `for (const [index, item] of a.entries())`
    // `impl Iterator<...>` says what the result can do without naming its type.
    // `use<T>`: the result holds its own handle and does not borrow `self`, so
    // the loop may assign the variable it came from.
    pub fn entries(&self) -> impl Iterator<Item = (i32, T)> + use<T> {
        // An array is far shorter than the largest `i32`.
        let numbered = self.iter().enumerate();
        numbered.map(|(index, item)| (index as i32, item))
    }

    /// `a.entries()` as a list of `[index, item]` pairs.
    pub fn entries_list(&self) -> Array<super::Tuple<(i32, T)>> {
        let pairs = self
            .entries()
            .map(|(index, item)| super::Tuple::<(i32, T)>::new(index, item))
            .collect();
        Array::from_vec(pairs)
    }

    /// `a.keys()` as a list of the indexes.
    pub fn keys_list(&self) -> Array<i32> {
        Array::from_vec((0..self.length()).collect())
    }

    /// `for (const item of a)`
    pub fn iter(&self) -> ArrayIter<T> {
        ArrayIter {
            array: self.clone(),
            next: 0,
        }
    }
}
