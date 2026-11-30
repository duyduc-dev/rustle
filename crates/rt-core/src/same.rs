//! `===` between the items of arrays.

use super::Str;
use std::rc::Rc;

/// A value that can be looked for in an array.
pub trait Same {
    /// `a === b`
    fn same(&self, other: &Self) -> bool;

    /// Like `===`, except that `NaN` is found too: what `includes` uses.
    // A method with a body here is what a type gets unless it writes its own.
    fn same_value_zero(&self, other: &Self) -> bool {
        self.same(other)
    }
}

impl Same for f64 {
    fn same(&self, other: &f64) -> bool {
        self == other
    }

    fn same_value_zero(&self, other: &f64) -> bool {
        self == other || (self.is_nan() && other.is_nan())
    }
}

impl Same for i32 {
    fn same(&self, other: &i32) -> bool {
        self == other
    }
}

impl Same for bool {
    fn same(&self, other: &bool) -> bool {
        self == other
    }
}

impl Same for Str {
    fn same(&self, other: &Str) -> bool {
        self == other
    }
}

/// Objects are the same only if they are the very same one.
impl<T> Same for Rc<T> {
    fn same(&self, other: &Rc<T>) -> bool {
        Rc::ptr_eq(self, other)
    }
}

/// `T | null`
impl<T: Same> Same for Option<T> {
    fn same(&self, other: &Option<T>) -> bool {
        match (self, other) {
            (Some(a), Some(b)) => a.same(b),
            (None, None) => true,
            _ => false,
        }
    }

    fn same_value_zero(&self, other: &Option<T>) -> bool {
        match (self, other) {
            (Some(a), Some(b)) => a.same_value_zero(b),
            (None, None) => true,
            _ => false,
        }
    }
}
