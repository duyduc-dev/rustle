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
    /// Lets go of the fields that can hold other objects: `None`, empty arrays.
    fn clear(&self);
}

// Values that exist once per thread. A Wasm module has a single thread.
thread_local! {
    static REGISTRY: RefCell<Vec<Weak<dyn Collect>>> = const { RefCell::new(Vec::new()) };
    /// Objects registered since the last collection.
    static REGISTERED_SINCE: Cell<usize> = const { Cell::new(0) };
    /// How many may be registered before the next one.
    static LIMIT: Cell<usize> = const { Cell::new(FIRST_LIMIT) };
    /// How long the registry may grow before dead entries are removed.
    static CLEAN_AT: Cell<usize> = const { Cell::new(CLEAN_FIRST) };
}

const FIRST_LIMIT: usize = 20_000;
const CLEAN_FIRST: usize = 4_096;

/// Notes a new object, so that the collector can find it. Gives it back.
pub fn register<T: Collect + 'static>(object: Rc<T>) -> Rc<T> {
    let weak: Weak<T> = Rc::downgrade(&object);
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.push(weak);
        // An object that was freed leaves its entry, which keeps its memory from
        // being used again. Most objects are freed by their counts, so the list
        // is cleaned whenever it has doubled: the cost stays in proportion.
        if registry.len() >= CLEAN_AT.get() {
            registry.retain(|entry| entry.strong_count() > 0);
            CLEAN_AT.set((registry.len() * 2).max(CLEAN_FIRST));
        }
    });
    REGISTERED_SINCE.set(REGISTERED_SINCE.get() + 1);
    object
}

/// How many objects are noted, some of them perhaps freed already.
pub fn registered() -> usize {
    REGISTRY.with(|registry| registry.borrow().len())
}

/// Runs a collection if many objects were made since the last one and many of
/// them are still there. The program calls this when a call from JavaScript ends,
/// when nothing is half done.
pub fn collect_if_needed() {
    if REGISTERED_SINCE.get() < LIMIT.get() {
        return;
    }
    // Objects that were freed by their counts have no cycles to find.
    let alive = REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.retain(|entry| entry.strong_count() > 0);
        registry.len()
    });
    if alive >= LIMIT.get() {
        collect();
    } else {
        REGISTERED_SINCE.set(0);
    }
}

pub(crate) fn take_registry() -> Vec<Weak<dyn Collect>> {
    REGISTRY.with(|registry| std::mem::take(&mut *registry.borrow_mut()))
}

pub(crate) fn restore_registry(survivors: Vec<Weak<dyn Collect>>) {
    // The next collection comes after as many new objects as there are old ones,
    // so that the cost of collecting stays in proportion to the allocation.
    LIMIT.set(survivors.len().max(FIRST_LIMIT));
    REGISTERED_SINCE.set(0);
    REGISTRY.with(|registry| registry.borrow_mut().extend(survivors));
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
