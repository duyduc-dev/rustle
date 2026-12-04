//! `splice`.

use super::Array;
use super::{out_of_range, position_from_end, relative_bound};

impl<T: Clone> Array<T> {
    /// `a.splice(start, count, ...items)`: takes `count` items out from `start`,
    /// puts `items` there, and returns what was taken out.
    pub fn splice(&self, start: impl Into<f64>, count: impl Into<f64>, items: Vec<T>) -> Array<T> {
        let removed: Vec<T> = {
            let mut own = self.items.borrow_mut();
            let start = relative_bound(start.into(), own.len());
            // As in JS, a fraction is dropped, and `NaN` or less than 0 takes
            // nothing. `max` turns `NaN` into 0.
            let most = (own.len() - start) as f64;
            let count = count.into().trunc().max(0.0).min(most) as usize;
            // `Vec` has the same operation. It hands out what it removed.
            own.splice(start..start + count, items).collect()
        };
        Array::from_vec(removed)
    }

    /// `a.toSpliced(start, count, ...items)`: `splice` on a copy, which is returned.
    pub fn to_spliced(
        &self,
        start: impl Into<f64>,
        count: impl Into<f64>,
        items: Vec<T>,
    ) -> Array<T> {
        let copy = self.copy();
        copy.splice(start, count, items);
        copy
    }

    /// `a.toSpliced(start)`
    pub fn to_spliced_from(&self, start: impl Into<f64>) -> Array<T> {
        self.to_spliced(start, f64::INFINITY, Vec::new())
    }

    /// `a.with(index, value)`: a copy with one item replaced. JS throws a
    /// `RangeError` for an index outside the array, so this stops.
    #[track_caller]
    pub fn with(&self, index: impl Into<f64>, value: T) -> Array<T> {
        let index = index.into();
        let mut items = self.items.borrow().clone();
        let Some(position) = position_from_end(index, items.len()) else {
            out_of_range(index, items.len());
        };
        items[position] = value;
        Array::from_vec(items)
    }

    /// `a.splice(start)`: takes out everything from `start`.
    pub fn splice_from(&self, start: impl Into<f64>) -> Array<T> {
        self.splice(start, f64::INFINITY, Vec::new())
    }
}
