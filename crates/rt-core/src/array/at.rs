//! `at`, `lastIndexOf` and `flat`.

use super::Array;
use super::Same;

impl<T: Clone> Array<T> {
    /// `a[index]` where `undefined` is allowed: `None` for an index that names no
    /// item, whether past the end, negative or not a whole number.
    pub fn lookup(&self, index: impl Into<f64>) -> Option<T> {
        let index = index.into();
        let items = self.items.borrow();
        if index.fract() == 0.0 && index >= 0.0 && index < items.len() as f64 {
            Some(items[index as usize].clone())
        } else {
            None
        }
    }

    /// `a.at(index)`, where a negative index counts from the end. `None` stands
    /// for the `undefined` of JS.
    pub fn at(&self, index: impl Into<f64>) -> Option<T> {
        let items = self.items.borrow();
        let position = super::position_from_end(index.into(), items.len())?;
        Some(items[position].clone())
    }
}

impl<T: Clone + Same> Array<T> {
    /// `a.lastIndexOf(item)`
    pub fn last_index_of(&self, item: &T) -> i32 {
        self.last_index_of_from(item, f64::INFINITY)
    }

    /// `a.lastIndexOf(item, from)`: looks backwards from `from`, which counts
    /// from the end if negative.
    pub fn last_index_of_from(&self, item: &T, from: impl Into<f64>) -> i32 {
        let items = self.items.borrow();
        let from = from.into();
        let whole = if from.is_nan() { 0.0 } else { from.trunc() };
        let length = items.len() as f64;
        let start = if whole < 0.0 { length + whole } else { whole };
        if start < 0.0 {
            return -1;
        }
        // How many items to look at, from the first.
        let end = (start + 1.0).min(length) as usize;
        let found = items[..end].iter().rposition(|found| found.same(item));
        // An array is far shorter than the largest `i32`.
        found.map_or(-1, |at| at as i32)
    }
}

// This `impl` is for arrays whose items are arrays.
impl<T: Clone> Array<Array<T>> {
    /// `a.flat()`: the items of the arrays, in one new array.
    pub fn flat(&self) -> Array<T> {
        let mut all = Vec::new();
        for inner in self.items.borrow().iter() {
            all.extend_from_slice(&inner.items.borrow());
        }
        Array::from_vec(all)
    }
}
