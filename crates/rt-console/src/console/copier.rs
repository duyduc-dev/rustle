//! Copying values that refer to each other.

use std::collections::HashMap;

use wasm_bindgen::JsValue;

/// A piece of work left to do. `Box<dyn FnOnce>` is any function that is called
/// once.
type Job = Box<dyn FnOnce(&mut Copier)>;

/// Copies the values of one `console.log`.
///
/// An object or array is made empty at once and filled later, from a list of
/// work. So a long chain needs no deep recursion, and a cycle ends: the second
/// time an object is met, the copy already made is used.
#[derive(Default)]
pub struct Copier {
    /// The copy of each shared value, by its address in memory.
    made: HashMap<usize, JsValue>,
    work: Vec<Job>,
}

impl Copier {
    /// The copy of the shared value at `address`, made with `create` and filled
    /// with `fill` if there is none yet.
    pub(super) fn shared(
        &mut self,
        address: usize,
        create: impl FnOnce() -> JsValue,
        fill: impl FnOnce(&mut Copier, &JsValue) + 'static,
    ) -> JsValue {
        if let Some(copy) = self.made.get(&address) {
            return copy.clone();
        }
        let copy = create();
        self.made.insert(address, copy.clone());
        let target = copy.clone();
        self.work
            .push(Box::new(move |copier| fill(copier, &target)));
        copy
    }

    /// Fills every copy made so far.
    pub(super) fn finish(&mut self) {
        while let Some(job) = self.work.pop() {
            job(self);
        }
    }
}
