//! Objects that refer to each other in a cycle are never freed by reference
//! counts alone. This lets the program find and free them, between calls.
//!
//! A type that can be part of a cycle implements `Trace` (which objects it holds)
//! and `Collect` (how to let go of them), and registers each object it makes.
//! `collect` then works as CPython's cycle collector does: from each object's
//! reference count it subtracts the references that come from other registered
//! objects. What is left over is held from outside (a variable, a closure, the
//! page), so those objects and everything they reach stay. The rest only refers
//! to itself, and letting go of its fields frees it.
//!
//! A closure is never looked into, but what it holds has a count that no traced
//! reference explains. So that counts as held from outside: a cycle through a
//! closure is never freed, but nothing in use ever is.

mod collect;
mod containers;
use super::*;
pub use collect::*;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// A reference from one thing to another that has its own reference count: an
/// object, an array, a map.
pub struct Edge<'a> {
    /// Where it is kept, the same for every handle to it.
    pub key: usize,
    /// How many handles there are to it.
    pub strong: usize,
    /// What it holds.
    pub node: &'a dyn Trace,
}

/// What the collector does at each reference.
pub trait Visit {
    fn edge(&mut self, edge: Edge<'_>);
}

/// Something that can say which others it refers to.
// `dyn Trace` is "any type that implements Trace", like a TS interface type.
pub trait Trace {
    fn trace(&self, visit: &mut dyn Visit);
}

/// An object that the collector can free, by letting go of what it holds.
pub trait Collect: Trace {
    /// Where the object is noted in the registry.
    fn slot(&self) -> &Slot;
    /// Lets go of the fields that can hold other objects: `None`, empty arrays.
    fn clear(&self);
}

/// Where an object is noted in the registry. Every registered object holds one,
/// and its entry is removed when the object is freed, so a dead object leaves
/// nothing behind and its memory can be used again at once.
pub struct Slot(Cell<usize>);

const NOWHERE: usize = usize::MAX;

impl Slot {
    pub fn new() -> Slot {
        Slot(Cell::new(NOWHERE))
    }
}

impl Default for Slot {
    fn default() -> Slot {
        Slot::new()
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let at = self.0.get();
        if at == NOWHERE {
            return;
        }
        // `try_with`: an object can outlive the registry while a thread ends.
        let _ = REGISTRY.try_with(|registry| {
            if let Ok(mut registry) = registry.try_borrow_mut() {
                registry.entries[at] = None;
                registry.free.push(at);
            }
        });
    }
}

/// The objects that can be in a cycle. A freed object leaves a gap that the next
/// one fills.
struct Registry {
    entries: Vec<Option<Weak<dyn Collect>>>,
    /// The gaps, the latest on top.
    free: Vec<usize>,
}

// Values that exist once per thread. A Wasm module has a single thread.
thread_local! {
    static REGISTRY: RefCell<Registry> = const {
        RefCell::new(Registry { entries: Vec::new(), free: Vec::new() })
    };
    /// Objects registered since the last collection.
    static REGISTERED_SINCE: Cell<usize> = const { Cell::new(0) };
    /// How many may be registered before the next one.
    static LIMIT: Cell<usize> = const { Cell::new(FIRST_LIMIT) };
}

const FIRST_LIMIT: usize = 20_000;

/// Notes a new object, so that the collector can find it. Gives it back.
pub fn register<T: Collect + 'static>(object: Rc<T>) -> Rc<T> {
    let weak: Weak<T> = Rc::downgrade(&object);
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let at = match registry.free.pop() {
            Some(at) => {
                registry.entries[at] = Some(weak);
                at
            }
            None => {
                registry.entries.push(Some(weak));
                registry.entries.len() - 1
            }
        };
        object.slot().0.set(at);
    });
    REGISTERED_SINCE.set(REGISTERED_SINCE.get() + 1);
    object
}

/// How many objects are noted.
pub fn registered() -> usize {
    REGISTRY.with(|registry| {
        let registry = registry.borrow();
        registry.entries.len() - registry.free.len()
    })
}

/// Runs a collection if many objects were made since the last one and many of
/// them are still there. The program calls this when a call from JavaScript ends,
/// when nothing is half done.
pub fn collect_if_needed() {
    if REGISTERED_SINCE.get() < LIMIT.get() {
        return;
    }
    // Objects that were freed by their counts have no cycles to find.
    if registered() >= LIMIT.get() {
        collect();
    } else {
        REGISTERED_SINCE.set(0);
    }
}

/// How many places the registry has, filled or not.
#[cfg(test)]
pub(crate) fn registry_size() -> usize {
    REGISTRY.with(|registry| registry.borrow().entries.len())
}

/// Every object that is still there. The registry is emptied, and the objects are
/// placed nowhere until `collected` puts the survivors back: the collection needs
/// the memory the registry holds, and an object freed meanwhile must not touch it.
pub(crate) fn take_live() -> Vec<Rc<dyn Collect>> {
    let entries = REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.free = Vec::new();
        std::mem::take(&mut registry.entries)
    });
    entries
        .iter()
        .flatten()
        .filter_map(Weak::upgrade)
        .inspect(|object| object.slot().0.set(NOWHERE))
        .collect()
}

/// After a collection: the registry is made again with the objects that are left,
/// next to each other, so that the gaps and the room that a large burst of
/// objects needed are given back. Every survivor is given its new place.
///
/// The next collection comes after as many new objects as there are old ones, so
/// that the cost of collecting stays in proportion to the allocation.
pub(crate) fn collected(survivors: &[Rc<dyn Collect>]) {
    let entries: Vec<Option<Weak<dyn Collect>>> = survivors
        .iter()
        .enumerate()
        .map(|(at, object)| {
            object.slot().0.set(at);
            Some(Rc::downgrade(object))
        })
        .collect();
    REGISTRY.with(|registry| registry.borrow_mut().entries = entries);
    LIMIT.set(survivors.len().max(FIRST_LIMIT));
    REGISTERED_SINCE.set(0);
}

// Plain values hold no objects.
impl Trace for i32 {
    fn trace(&self, _: &mut dyn Visit) {}
}
impl Trace for f64 {
    fn trace(&self, _: &mut dyn Visit) {}
}
impl Trace for bool {
    fn trace(&self, _: &mut dyn Visit) {}
}
impl Trace for () {
    fn trace(&self, _: &mut dyn Visit) {}
}

impl<T: Trace> Trace for Option<T> {
    fn trace(&self, visit: &mut dyn Visit) {
        if let Some(value) = self {
            value.trace(visit);
        }
    }
}

impl<T: Trace> Trace for Vec<T> {
    fn trace(&self, visit: &mut dyn Visit) {
        for item in self {
            item.trace(visit);
        }
    }
}

/// A handle to an object: a reference that counts.
impl<T: Trace> Trace for Rc<T> {
    fn trace(&self, visit: &mut dyn Visit) {
        visit.edge(Edge {
            key: Rc::as_ptr(self) as *const u8 as usize,
            strong: Rc::strong_count(self),
            node: &**self,
        });
    }
}
