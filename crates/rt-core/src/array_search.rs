//! Looking for a value in an array: `indexOf` and `includes`.

use super::Array;
use super::Same;
use super::relative_bound;

impl<T: Clone + Same> Array<T> {
    /// `a.indexOf(item)`
    pub fn index_of(&self, item: &T) -> i32 {
        self.index_of_from(item, 0.0)
    }

    /// `a.indexOf(item, from)`
    pub fn index_of_from(&self, item: &T, from: impl Into<f64>) -> i32 {
        self.position_from(from.into(), |found| found.same(item))
    }

    /// `a.includes(item)`
    pub fn includes(&self, item: &T) -> bool {
        self.includes_from(item, 0.0)
    }

    /// `a.includes(item, from)`
    pub fn includes_from(&self, item: &T, from: impl Into<f64>) -> bool {
        self.position_from(from.into(), |found| found.same_value_zero(item)) >= 0
    }

    /// The first position at or after `from` whose item matches, or -1.
    fn position_from(&self, from: f64, matches: impl Fn(&T) -> bool) -> i32 {
        let items = self.items.borrow();
        let start = relative_bound(from, items.len());
        let found = items[start..].iter().position(matches);
        // An array is far shorter than the largest `i32`.
        found.map_or(-1, |skipped| (start + skipped) as i32)
    }
}
