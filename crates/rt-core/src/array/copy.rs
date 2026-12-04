//! New arrays from old ones, `slice` and `concat`, and `reverse`.

use super::Array;
use super::relative_bound;

impl<T: Clone> Array<T> {
    /// `a.slice()`
    pub fn copy(&self) -> Array<T> {
        Array::from_vec(self.items.borrow().clone())
    }

    /// `a.slice(start, end)`
    pub fn slice(&self, start: impl Into<f64>, end: impl Into<f64>) -> Array<T> {
        let items = self.items.borrow();
        let start = relative_bound(start.into(), items.len());
        let end = relative_bound(end.into(), items.len());
        // Nothing, if the end comes before the start.
        Array::from_vec(items.get(start..end).unwrap_or_default().to_vec())
    }

    /// `a.slice(start)`
    pub fn slice_from(&self, start: impl Into<f64>) -> Array<T> {
        self.slice(start, self.length())
    }

    /// `a.concat(b, c)`
    pub fn concat(&self, others: &[&Array<T>]) -> Array<T> {
        let mut all = self.items.borrow().clone();
        for other in others {
            all.extend_from_slice(&other.items.borrow());
        }
        Array::from_vec(all)
    }

    /// `a.fill(value, start, end)`: changes the array and returns it.
    pub fn fill(&self, value: T, start: impl Into<f64>, end: impl Into<f64>) -> Array<T> {
        {
            let mut items = self.items.borrow_mut();
            let start = relative_bound(start.into(), items.len());
            let end = relative_bound(end.into(), items.len());
            for slot in items.iter_mut().take(end).skip(start) {
                *slot = value.clone();
            }
        }
        self.clone()
    }

    /// `a.reverse()`, which changes the array and returns it.
    pub fn reverse(&self) -> Array<T> {
        self.items.borrow_mut().reverse();
        self.clone()
    }
}
