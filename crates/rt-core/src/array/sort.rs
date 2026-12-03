//! `sort`.
//!
//! Rust's own sort may stop the program when the comparison is inconsistent,
//! which JS allows, so this is V8's own sort, ported (see `array_timsort`).

use super::Array;
use super::Str;
use super::timsort::timsort;

impl<T: Clone> Array<T> {
    /// `a.sort(compare)`, which changes the array and returns it.
    // `R: Into<f64>` lets the comparison return an `i32` or a `number`.
    pub fn sort<R: Into<f64>>(&self, compare: impl Fn(T, T) -> R) -> Array<T> {
        // As in JS, a copy is sorted and then written back, so the comparison
        // sees the array as it was.
        let items = self.items.borrow().clone();
        let count = items.len();
        // `NaN` counts as "equal", as in JS.
        let sorted = timsort(items, |a, b| compare(a.clone(), b.clone()).into());
        let old: Vec<T> = {
            let mut items = self.items.borrow_mut();
            // The comparison may have made the array shorter or longer.
            let end = count.min(items.len());
            items.splice(..end, sorted).collect()
        };
        // Freed after the borrow has ended.
        drop(old);
        self.clone()
    }

    /// `a.sort()`: the items are compared as text, code unit by code unit, so 10
    /// comes before 9. Each item is turned into text once.
    pub fn sort_by_text(&self, key: impl Fn(&T) -> Str) -> Array<T> {
        let keyed: Vec<(Str, T)> = self
            .items
            .borrow()
            .iter()
            .map(|item| (key(item), item.clone()))
            .collect();
        let count = keyed.len();
        let sorted = timsort(keyed, |a, b| f64::from(a.0.cmp(&b.0) as i32));
        let old: Vec<T> = {
            let mut items = self.items.borrow_mut();
            let end = count.min(items.len());
            items
                .splice(..end, sorted.into_iter().map(|(_, item)| item))
                .collect()
        };
        drop(old);
        self.clone()
    }
}
