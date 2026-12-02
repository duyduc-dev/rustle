//! Arrays, maps, sets and fields, as the collector sees them.

use super::gc::{Edge, Trace, Visit};
use super::table::Table;
use super::{Array, Field, Key, Map, Set, Str, Tuple};
use std::rc::Rc;

impl Trace for Str {
    fn trace(&self, _: &mut dyn Visit) {}
}

impl<T: Trace + Default> Field<T> {
    /// Lets go of what the field holds, for the collector.
    pub fn clear(&self) {
        let old = self.value.replace(T::default());
        // Dropped after the borrow has ended.
        drop(old);
    }
}

impl<T: Trace> Trace for Field<T> {
    fn trace(&self, visit: &mut dyn Visit) {
        self.value.borrow().trace(visit);
    }
}

impl<T: Trace> Trace for Array<T> {
    fn trace(&self, visit: &mut dyn Visit) {
        let items = self.items.borrow();
        visit.edge(Edge {
            key: Rc::as_ptr(&self.items) as *const u8 as usize,
            strong: Rc::strong_count(&self.items),
            node: &*items,
        });
    }
}

impl<T: Trace> Trace for Tuple<T> {
    fn trace(&self, visit: &mut dyn Visit) {
        let items = self.items.borrow();
        visit.edge(Edge {
            key: Rc::as_ptr(&self.items) as *const u8 as usize,
            strong: Rc::strong_count(&self.items),
            node: &*items,
        });
    }
}

// The items of a tuple, which `Tuple` hands to the collector as one node.
impl<A: Trace, B: Trace> Trace for (A, B) {
    fn trace(&self, visit: &mut dyn Visit) {
        self.0.trace(visit);
        self.1.trace(visit);
    }
}

impl<A: Trace, B: Trace, C: Trace> Trace for (A, B, C) {
    fn trace(&self, visit: &mut dyn Visit) {
        self.0.trace(visit);
        self.1.trace(visit);
        self.2.trace(visit);
    }
}

impl<A: Trace, B: Trace, C: Trace, D: Trace> Trace for (A, B, C, D) {
    fn trace(&self, visit: &mut dyn Visit) {
        self.0.trace(visit);
        self.1.trace(visit);
        self.2.trace(visit);
        self.3.trace(visit);
    }
}

impl<K: Key + Trace, V: Clone + Trace + 'static> Trace for Table<K, V> {
    fn trace(&self, visit: &mut dyn Visit) {
        for (key, value) in self.entries.iter().flatten() {
            key.trace(visit);
            value.trace(visit);
        }
    }
}

impl<K: Key + Trace, V: Clone + Trace + 'static> Trace for Map<K, V> {
    fn trace(&self, visit: &mut dyn Visit) {
        let table = self.table.borrow();
        visit.edge(Edge {
            key: Rc::as_ptr(&self.table) as *const u8 as usize,
            strong: Rc::strong_count(&self.table),
            node: &*table,
        });
    }
}

impl<T: Key + Trace> Trace for Set<T> {
    fn trace(&self, visit: &mut dyn Visit) {
        self.members.trace(visit);
    }
}

impl<T: Trace + 'static> Trace for super::Chained<T> {
    fn trace(&self, visit: &mut dyn Visit) {
        if let Some(value) = self.value.borrow().as_ref() {
            value.trace(visit);
        }
    }
}

impl<V: Clone + Trace + 'static> Trace for super::Record<V> {
    fn trace(&self, visit: &mut dyn Visit) {
        self.entries.trace(visit);
    }
}
