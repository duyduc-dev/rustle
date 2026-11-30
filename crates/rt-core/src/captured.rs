//! `Captured`, a value held by a closure.

use super::release;
use std::ops::Deref;

/// A value held by a closure that may itself lead to more closures, such as the
/// previous function in a chain. It is used like the value itself, but is freed
/// through `release`, so that long chains do not overflow the stack.
// The `Option` is only ever empty while the value is being freed.
pub struct Captured<T: 'static>(Option<T>);

// `Deref` is what lets a `Captured<T>` be used wherever a `T` is expected, much
// like a wrapper that forwards everything.
impl<T: 'static> Deref for Captured<T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        self.0.as_ref().expect("present until dropped")
    }
}

impl<T: 'static> Drop for Captured<T> {
    fn drop(&mut self) {
        if let Some(value) = self.0.take() {
            release(value);
        }
    }
}

impl<T: 'static> Captured<T> {
    pub fn new(value: T) -> Captured<T> {
        Captured(Some(value))
    }
}
