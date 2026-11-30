//! String literals, each made only once.

use super::Str;
use std::cell::RefCell;

// `thread_local!` declares a global variable, one for each thread, like a
// module-level `const` in TS. A Wasm program has one thread. `RefCell` lets the
// list inside be changed.
thread_local! {
    /// The literals made so far, each at its number.
    static MADE: RefCell<Vec<Option<Str>>> = const { RefCell::new(Vec::new()) };
}

impl Str {
    /// The literal with this number in the generated file. It is made when first
    /// used and shared from then on, so using it again copies only a handle.
    /// Appending to a copy leaves the literal as it was.
    pub fn literal(number: usize, text: &str) -> Str {
        made_once(number, || Str::new(text))
    }

    /// A literal with an unpaired surrogate, which Rust cannot write as text.
    pub fn literal_units(number: usize, units: &[u16]) -> Str {
        made_once(number, || Str::from_units(units.to_vec()))
    }
}

/// The string kept under `number`, after `make` has made it if need be.
fn made_once(number: usize, make: impl FnOnce() -> Str) -> Str {
    MADE.with_borrow_mut(|made| {
        if number >= made.len() {
            made.resize(number + 1, None);
        }
        made[number].get_or_insert_with(make).clone()
    })
}
