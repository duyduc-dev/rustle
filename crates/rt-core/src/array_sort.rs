//! `sort`.
//!
//! Rust's own sort may stop the program when the comparison is inconsistent,
//! which JS allows, so this is a merge sort of our own.

use super::Array;

impl<T: Clone> Array<T> {
    /// `a.sort(compare)`, which changes the array and returns it.
    // `R: Into<f64>` lets the comparison return an `i32` or a `number`.
    pub fn sort<R: Into<f64>>(&self, compare: impl Fn(T, T) -> R) -> Array<T> {
        // As in JS, a copy is sorted and then written back, so the comparison
        // sees the array as it was.
        let items = self.items.borrow().clone();
        let count = items.len();
        // `NaN` is not below zero, so it counts as "equal", as in JS.
        let sorted = merge_sort(items, |a, b| compare(a.clone(), b.clone()).into() < 0.0);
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
}

/// Sorts by merging neighboring runs, twice as long in each round. Equal items
/// keep their order. `goes_before(b, a)` asks whether `b` must come before `a`.
fn merge_sort<T: Clone>(mut items: Vec<T>, goes_before: impl Fn(&T, &T) -> bool) -> Vec<T> {
    let mut merged = Vec::with_capacity(items.len());
    let mut width = 1;
    while width < items.len() {
        for pair in items.chunks(2 * width) {
            let (mut left, mut right) = pair.split_at(width.min(pair.len()));
            // Takes the first of one run or the other while both have items.
            while let (Some(a), Some(b)) = (left.first(), right.first()) {
                if goes_before(b, a) {
                    merged.push(b.clone());
                    right = &right[1..];
                } else {
                    merged.push(a.clone());
                    left = &left[1..];
                }
            }
            merged.extend_from_slice(left);
            merged.extend_from_slice(right);
        }
        std::mem::swap(&mut items, &mut merged);
        merged.clear();
        width *= 2;
    }
    items
}
