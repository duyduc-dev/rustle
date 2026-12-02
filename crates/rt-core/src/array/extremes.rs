//! `Math.max(...a)` and `Math.min(...a)` of a list of numbers.

use super::Array;

impl Array<f64> {
    /// `Math.max(...a)`: `-Infinity` for no items, `NaN` if any is, and `0`
    /// above `-0`.
    pub fn largest(&self) -> f64 {
        self.items.borrow().iter().fold(f64::NEG_INFINITY, |a, &b| {
            if a.is_nan() || b.is_nan() {
                f64::NAN
            } else if a > b || (a == b && b.is_sign_negative()) {
                a
            } else {
                b
            }
        })
    }

    /// `Math.min(...a)`: `Infinity` for no items, `NaN` if any is, and `-0`
    /// below `0`.
    pub fn smallest(&self) -> f64 {
        self.items.borrow().iter().fold(f64::INFINITY, |a, &b| {
            if a.is_nan() || b.is_nan() {
                f64::NAN
            } else if a < b || (a == b && a.is_sign_negative()) {
                a
            } else {
                b
            }
        })
    }
}

impl Array<i32> {
    /// `Math.max(...a)`. An `i32` cannot be `-Infinity`, so no items stop.
    #[track_caller]
    pub fn largest_whole(&self) -> i32 {
        let items = self.items.borrow();
        *items
            .iter()
            .max()
            .expect("Math.max of no items is -Infinity")
    }

    /// `Math.min(...a)`. No items stop, as for `largest_whole`.
    #[track_caller]
    pub fn smallest_whole(&self) -> i32 {
        let items = self.items.borrow();
        *items
            .iter()
            .min()
            .expect("Math.min of no items is Infinity")
    }
}
