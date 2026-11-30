//! Freeing long chains without deep recursion.

use std::any::Any;
use std::cell::{Cell, RefCell};

/// How many `release` calls may be nested before the rest is put aside.
pub(crate) const NESTED_RELEASES: u32 = 200;

// Values that exist once per thread. A Wasm module has a single thread, so these
// are its globals. `Box<dyn Any>` holds a value of any type.
thread_local! {
    static RELEASE_DEPTH: Cell<u32> = const { Cell::new(0) };
    static RELEASE_LATER: RefCell<Vec<Box<dyn Any>>> = const { RefCell::new(Vec::new()) };
}

/// Frees a value held by an object that is itself being freed, without letting
/// the calls nest forever: a linked list of a million objects would otherwise
/// overflow the stack.
pub fn release<T: 'static>(value: T) {
    let depth = RELEASE_DEPTH.get();
    if depth >= NESTED_RELEASES {
        // The outermost call frees it, from a shallow stack.
        RELEASE_LATER.with(|later| later.borrow_mut().push(Box::new(value)));
        return;
    }
    RELEASE_DEPTH.set(depth + 1);
    drop(value);
    if depth == 0 {
        // Freeing one of these may put more aside.
        while let Some(next) = RELEASE_LATER.with(|later| later.borrow_mut().pop()) {
            drop(next);
        }
    }
    RELEASE_DEPTH.set(depth);
}
