//! Arrays that JavaScript passes to an export, or gets from one.
//!
//! The call works on a copy, and what it changes is written back, so that to the
//! caller it is one array, as in JavaScript. That cannot go on after the call, so
//! an array that the program keeps stops it.

use super::Item;
use crate::__rt::Array;
use wasm_bindgen::prelude::*;

/// An array that JavaScript has lent to a call.
pub struct Lent<T> {
    /// The caller's array.
    source: JsValue,
    /// The copy.
    array: Array<T>,
    /// Does this one look after the JavaScript array? An earlier `Lent` may
    /// already do so.
    first: bool,
    /// The items on arrival, kept if the function may change the array.
    before: Option<Vec<T>>,
}

impl<T: Item> Lent<T> {
    #[track_caller]
    pub fn new(value: JsValue) -> Lent<T> {
        if !js_sys::Array::is_array(&value) {
            panic!("expected an array");
        }
        // `unchecked_ref` reads the value as an array, which was just checked.
        let items = match T::read(value.unchecked_ref()) {
            Ok(items) => items,
            Err(wrong) => panic!("{wrong}"),
        };
        Lent {
            source: value,
            first: true,
            before: None,
            array: Array::from_vec(items),
        }
    }

    /// For an array that the function may change: what it changes is written
    /// back. A `readonly` one needs neither the second copy nor the comparison.
    pub fn writing_back(mut self) -> Lent<T> {
        if self.first {
            self.before = Some(self.array.with_items(|items| items.to_vec()));
        }
        self
    }

    /// For another parameter of the same call, which may be given the same
    /// array: then both mean one copy, too.
    #[track_caller]
    pub fn beside(value: JsValue, earlier: &[&Lent<T>]) -> Lent<T> {
        // `==` between JavaScript values is `===`.
        match earlier.iter().find(|lent| lent.source == value) {
            Some(lent) => Lent {
                source: lent.source.clone(),
                array: lent.array.clone(),
                first: false,
                before: None,
            },
            None => Lent::new(value),
        }
    }

    /// Stops if this is also the array of a parameter with another kind of item:
    /// one copy cannot be both. TypeScript allows it for `number[]` beside
    /// `i32[]`, and for an empty array.
    #[track_caller]
    pub fn apart_from<U>(self, other: &Lent<U>) -> Lent<T> {
        if self.source == other.source {
            panic!("one array cannot be passed for two parameters of different types");
        }
        self
    }

    /// A handle for the function to work with.
    pub fn array(&self) -> Array<T> {
        self.array.clone()
    }

    /// Writes what the call changed into the caller's array.
    // Taking `self`, not `&self`, uses the `Lent` up: it cannot be used again.
    #[track_caller]
    pub fn give_back(self) {
        if !self.first {
            return;
        }
        // The function's own handles are gone now. Another one is kept.
        if self.array.handles() > 1 {
            panic!(
                "the program keeps an array from JavaScript after the call: keep a copy, such as \
                 `values.slice()`"
            );
        }
        let Some(before) = self.before else {
            return;
        };
        let written = self.array.with_items(|now| {
            let unchanged = now.len() == before.len()
                && now.iter().zip(&before).all(|(now, was)| now.unchanged(was));
            unchanged || T::write(self.source.unchecked_ref(), now)
        });
        // Outside the closure, so that the stop names the line of the export.
        if !written {
            panic!("the array from JavaScript cannot be changed");
        }
    }
}

/// What JavaScript receives for an array that a function returns: its own array
/// back, if the function returns one that was lent, and otherwise a new one.
#[track_caller]
pub fn returned<T: Item>(result: Array<T>, lent: &[&Lent<T>]) -> JsValue {
    if let Some(lent) = lent.iter().find(|lent| lent.array.shares_with(&result)) {
        return lent.source.clone();
    }
    if result.handles() > 1 {
        panic!(
            "the program keeps the array it returns, so JavaScript cannot share it: return a \
             copy, such as `.slice()`"
        );
    }
    result.with_items(T::new_array).into()
}
