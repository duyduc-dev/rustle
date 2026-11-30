//! `Global`, a variable declared at the top of the file.

use std::cell::RefCell;
use std::thread::LocalKey;

/// A variable that any function may read and change. It is empty until the
/// program, while loading, gives it its first value.
pub struct Global<T> {
    value: RefCell<Option<T>>,
}

impl<T> Global<T> {
    // `const fn` can run while compiling, which a `static` needs.
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Global<T> {
        Global {
            value: RefCell::new(None),
        }
    }
}

/// Reading and writing what `thread_local!` declares.
// A trait can add methods to a type of another library: here to `LocalKey`, the
// type of a `thread_local!` static. `'static` means "lives as long as the
// program".
pub trait GlobalVariable<T> {
    /// A copy of the value, which for strings and objects copies only a handle.
    fn read(&'static self) -> T;
    fn write(&'static self, value: T);
}

impl<T: Clone> GlobalVariable<T> for LocalKey<Global<T>> {
    #[track_caller]
    fn read(&'static self) -> T {
        match self.with(|global| global.value.borrow().clone()) {
            Some(value) => value,
            // A function called by an earlier initial value got here too soon.
            None => panic!("a top-level variable is used before it has a value"),
        }
    }

    fn write(&'static self, value: T) {
        // The old value is dropped after the borrow has ended.
        let old = self.with(|global| global.value.replace(Some(value)));
        drop(old);
    }
}
