//! `Tuple`, a fixed list of items that may have different types: `[number, string]`.

use std::cell::RefCell;
use std::rc::Rc;

/// A JavaScript array used as a tuple. `T` is the Rust tuple of the item types,
/// such as `(f64, Str)`.
///
/// Like `Array`, cloning gives another handle to the same items, as `const b = a`
/// does in TS, and any handle can change them. Items are read and written by
/// position, with `get_0`, `set_1` and so on; each call borrows the items only
/// while it runs.
#[derive(Clone)]
pub struct Tuple<T> {
    pub(crate) items: Rc<RefCell<T>>,
}

impl<T> Tuple<T> {
    /// Where the items are kept, which is the same for every handle to this tuple.
    pub fn address(&self) -> usize {
        Rc::as_ptr(&self.items) as *const u8 as usize
    }
}

impl<A: Clone, B: Clone> Tuple<(A, B)> {
    /// `[a, b]`
    pub fn new(a: A, b: B) -> Tuple<(A, B)> {
        Tuple {
            items: Rc::new(RefCell::new((a, b))),
        }
    }
    pub fn get_0(&self) -> A {
        self.items.borrow().0.clone()
    }
    pub fn get_1(&self) -> B {
        self.items.borrow().1.clone()
    }
    pub fn set_0(&self, value: A) {
        // The old value is dropped after the borrow has ended.
        let old = std::mem::replace(&mut self.items.borrow_mut().0, value);
        drop(old);
    }
    pub fn set_1(&self, value: B) {
        let old = std::mem::replace(&mut self.items.borrow_mut().1, value);
        drop(old);
    }
}

impl<A: Clone, B: Clone, C: Clone> Tuple<(A, B, C)> {
    /// `[a, b, c]`
    pub fn new(a: A, b: B, c: C) -> Tuple<(A, B, C)> {
        Tuple {
            items: Rc::new(RefCell::new((a, b, c))),
        }
    }
    pub fn get_0(&self) -> A {
        self.items.borrow().0.clone()
    }
    pub fn get_1(&self) -> B {
        self.items.borrow().1.clone()
    }
    pub fn get_2(&self) -> C {
        self.items.borrow().2.clone()
    }
    pub fn set_0(&self, value: A) {
        let old = std::mem::replace(&mut self.items.borrow_mut().0, value);
        drop(old);
    }
    pub fn set_1(&self, value: B) {
        let old = std::mem::replace(&mut self.items.borrow_mut().1, value);
        drop(old);
    }
    pub fn set_2(&self, value: C) {
        let old = std::mem::replace(&mut self.items.borrow_mut().2, value);
        drop(old);
    }
}

impl<A: Clone, B: Clone, C: Clone, D: Clone> Tuple<(A, B, C, D)> {
    /// `[a, b, c, d]`
    pub fn new(a: A, b: B, c: C, d: D) -> Tuple<(A, B, C, D)> {
        Tuple {
            items: Rc::new(RefCell::new((a, b, c, d))),
        }
    }
    pub fn get_0(&self) -> A {
        self.items.borrow().0.clone()
    }
    pub fn get_1(&self) -> B {
        self.items.borrow().1.clone()
    }
    pub fn get_2(&self) -> C {
        self.items.borrow().2.clone()
    }
    pub fn get_3(&self) -> D {
        self.items.borrow().3.clone()
    }
    pub fn set_0(&self, value: A) {
        let old = std::mem::replace(&mut self.items.borrow_mut().0, value);
        drop(old);
    }
    pub fn set_1(&self, value: B) {
        let old = std::mem::replace(&mut self.items.borrow_mut().1, value);
        drop(old);
    }
    pub fn set_2(&self, value: C) {
        let old = std::mem::replace(&mut self.items.borrow_mut().2, value);
        drop(old);
    }
    pub fn set_3(&self, value: D) {
        let old = std::mem::replace(&mut self.items.borrow_mut().3, value);
        drop(old);
    }
}
