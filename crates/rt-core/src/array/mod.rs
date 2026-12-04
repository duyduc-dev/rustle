//! `Array`, a JavaScript array.

mod at;
mod copy;
mod extremes;
mod iter;
mod join;
mod lend;
mod methods;
mod range;
mod search;
mod sort;
mod splice;
mod timsort;
mod timsort_gallop;
mod timsort_high;
mod timsort_low;
use super::*;
pub use iter::*;
pub use join::*;

use super::Index;
use std::cell::RefCell;
use std::rc::Rc;

/// A JavaScript array.
///
/// Cloning an `Array` gives another handle to the same items, like `const b = a`
/// in TS: `Rc` shares them, and `RefCell` lets any handle change them. Each method
/// borrows the items only while it runs, so calls can be nested freely, as in
/// `a.push(a.get(0))`.
// `<T>` is a generic type parameter, as in TS. `T: Clone` below means the items
// can be copied, which for strings and arrays copies only the handle.
#[derive(Clone)]
pub struct Array<T> {
    pub(crate) items: Rc<RefCell<Vec<T>>>,
}

impl<T: Clone> Default for Array<T> {
    fn default() -> Array<T> {
        Array::new()
    }
}

impl<T: Clone> Array<T> {
    /// `[]`
    pub fn new() -> Array<T> {
        Array::from_vec(Vec::new())
    }

    /// `[a, b, c]`
    pub fn from_vec(items: Vec<T>) -> Array<T> {
        Array {
            items: Rc::new(RefCell::new(items)),
        }
    }

    /// `a.length`
    /// Where the items are kept, which is the same for every handle to this
    /// array.
    pub fn address(&self) -> usize {
        Rc::as_ptr(&self.items) as *const u8 as usize
    }

    /// The items for a short read, which runs no code of the program: it only
    /// looks. An ordinary `borrow()` counts the readers (a write, a check, a write
    /// again), which in a hot loop costs more than the read itself. This one only
    /// checks that nobody is writing, and stops if somebody is, as `borrow()` does.
    ///
    /// `unsafe` is Rust's "the compiler cannot check this, I did": here that the
    /// array is not changed while the reference lives. A TS comparison: a `readonly`
    /// view that you promise yourself nobody writes through meanwhile.
    ///
    /// SAFETY (for each caller): the reference is used only for a clone, a length,
    /// or the closure of `with_item`, which codegen writes only when it is quiet
    /// (`is_quiet`: no effects, no code of the program or the page). Wasm runs one
    /// thread, so nothing else can change the array during that.
    #[inline(always)]
    fn glance(&self) -> &Vec<T> {
        unsafe { self.items.try_borrow_unguarded() }.expect("the array is being changed")
    }

    pub fn length(&self) -> i32 {
        i32::try_from(self.glance().len()).expect("array is too long")
    }

    /// `a[index]`. Stops where JS would give `undefined`.
    #[track_caller]
    pub fn get(&self, index: impl Index) -> T {
        let items = self.glance();
        items[index.position(items.len())].clone()
    }

    /// `f(a[index])`, with the item lent to `f`: reading something inside it then
    /// takes no handle of its own to it. `f` must not change this array.
    // `impl FnOnce(&T) -> R` is a closure that borrows the item and gives an `R`.
    #[inline]
    #[track_caller]
    pub fn with_item<R>(&self, index: impl Index, f: impl FnOnce(&T) -> R) -> R {
        let items = self.glance();
        f(&items[index.position(items.len())])
    }

    /// `a[index] = value`. Stops where JS would make the array longer.
    #[track_caller]
    pub fn set(&self, index: impl Index, value: T) {
        let mut items = self.items.borrow_mut();
        let position = index.position(items.len());
        items[position] = value;
    }

    /// `a.length = n`. Stops where JS would make the array longer (it would hold
    /// holes) or where `n` is not a valid length.
    #[track_caller]
    pub fn set_length(&self, length: impl Into<f64>) {
        let length: f64 = length.into();
        let mut items = self.items.borrow_mut();
        if length.fract() != 0.0 || length < 0.0 || length > items.len() as f64 {
            panic!("a.length = {length}: an array can only be made shorter");
        }
        items.truncate(length as usize);
    }

    /// `a.push(value)`, which returns the new length.
    pub fn push(&self, value: T) -> i32 {
        self.items.borrow_mut().push(value);
        self.length()
    }

    /// `a.pop()` where the result is used. Stops if there is nothing to return.
    #[track_caller]
    pub fn pop(&self) -> T {
        let last = self.items.borrow_mut().pop();
        match last {
            Some(item) => item,
            None => panic!("pop() on an empty array has no value"),
        }
    }

    /// `a.pop();` on its own, which is allowed on an empty array.
    pub fn remove_last(&self) {
        self.items.borrow_mut().pop();
    }

    /// `a.shift()` where the result is used. Stops if there is nothing to return.
    #[track_caller]
    pub fn shift(&self) -> T {
        match self.take_first() {
            Some(item) => item,
            None => panic!("shift() on an empty array has no value"),
        }
    }

    /// `a.shift();` on its own, which is allowed on an empty array.
    pub fn remove_first(&self) {
        self.take_first();
    }

    fn take_first(&self) -> Option<T> {
        let mut items = self.items.borrow_mut();
        // `then` runs the closure only if the condition holds.
        (!items.is_empty()).then(|| items.remove(0))
    }

    /// `a.unshift(value)`, which returns the new length.
    pub fn unshift(&self, value: T) -> i32 {
        self.items.borrow_mut().insert(0, value);
        self.length()
    }

    /// `a.push(x, ...b)`: `more` is a new array holding what is added.
    pub fn append(&self, more: Array<T>) -> i32 {
        // `take` moves the items out, leaving an empty `Vec` behind.
        let added = more.items.take();
        self.items.borrow_mut().extend(added);
        self.length()
    }

    /// `a.unshift(x, ...b)`, likewise.
    pub fn prepend(&self, more: Array<T>) -> i32 {
        let added = more.items.take();
        // Replaces the empty range at the start with what is added.
        self.items.borrow_mut().splice(0..0, added);
        self.length()
    }

    /// The item at a position, if the array still reaches that far.
    pub(crate) fn item(&self, index: i32) -> Option<T> {
        self.items.borrow().get(index as usize).cloned()
    }
}
