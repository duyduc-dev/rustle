//! `Map`, a JavaScript map.

use super::Key;
use super::Walk;
use super::table::Table;
use std::cell::RefCell;
use std::rc::Rc;

/// A JavaScript `Map`. Like an array, it is shared: cloning gives another handle.
pub struct Map<K: Key, V: Clone + 'static> {
    pub(crate) table: Rc<RefCell<Table<K, V>>>,
}

impl<K: Key, V: Clone + 'static> Clone for Map<K, V> {
    fn clone(&self) -> Map<K, V> {
        Map {
            table: Rc::clone(&self.table),
        }
    }
}

impl<K: Key, V: Clone + 'static> Default for Map<K, V> {
    fn default() -> Map<K, V> {
        Map::new()
    }
}

impl<K: Key, V: Clone + 'static> Map<K, V> {
    /// `new Map()`
    pub fn new() -> Map<K, V> {
        Map {
            table: Rc::new(RefCell::new(Table::new())),
        }
    }

    /// Where the entries are kept, the same for every handle to this map.
    /// `new Map(pairs)`: later pairs replace earlier ones with the same key.
    pub fn from_pairs(pairs: &super::Array<super::Tuple<(K, V)>>) -> Map<K, V> {
        let map = Map::new();
        for pair in pairs.iter() {
            map.set(pair.get_0(), pair.get_1());
        }
        map
    }

    pub fn address(&self) -> usize {
        Rc::as_ptr(&self.table) as *const u8 as usize
    }

    /// `map.size`
    pub fn size(&self) -> i32 {
        i32::try_from(self.table.borrow().len()).expect("map is too large")
    }

    /// `map.get(key)`, with `None` where JS gives `undefined`.
    pub fn get(&self, key: &K) -> Option<V> {
        self.table.borrow().get(key).cloned()
    }

    /// `map.has(key)`
    pub fn has(&self, key: &K) -> bool {
        self.table.borrow().get(key).is_some()
    }

    /// `map.set(key, value)`, which returns the map.
    pub fn set(&self, key: K, value: V) -> Map<K, V> {
        let old = self.table.borrow_mut().set(key, value);
        // Freed after the borrow has ended.
        drop(old);
        self.clone()
    }

    /// `map.delete(key)`: whether it was there.
    pub fn delete(&self, key: &K) -> bool {
        let removed = self.table.borrow_mut().remove(key);
        removed.is_some()
    }

    /// `map.clear()`
    pub fn clear(&self) {
        let removed = self.table.borrow_mut().clear();
        drop(removed);
    }

    /// The entries in order, also for the console.
    pub fn entries(&self) -> Walk<K, V> {
        Walk::new(&self.table)
    }

    /// `map.entries()` as a list of `[key, value]` pairs, in order.
    pub fn entries_list(&self) -> super::Array<super::Tuple<(K, V)>>
    where
        K: Clone,
    {
        let pairs = self
            .entries()
            .map(|(key, value)| super::Tuple::<(K, V)>::new(key, value))
            .collect();
        super::Array::from_vec(pairs)
    }

    /// `map.forEach(f)`
    pub fn for_each<R>(&self, f: impl Fn(V, K) -> R) {
        for (key, value) in self.entries() {
            f(value, key);
        }
    }

    /// `map.keys()`, to loop over.
    pub fn keys(&self) -> Keys<K, V> {
        Keys(self.clone())
    }

    /// `map.values()`, to loop over.
    pub fn values(&self) -> Values<K, V> {
        Values(self.clone())
    }
}

pub struct Keys<K: Key, V: Clone + 'static>(Map<K, V>);

impl<K: Key, V: Clone + 'static> Keys<K, V> {
    // `impl Iterator<Item = K>` is "something to loop over that gives keys".
    pub fn iter(&self) -> impl Iterator<Item = K> + use<K, V> {
        self.0.entries().map(|(key, _)| key)
    }
}

pub struct Values<K: Key, V: Clone + 'static>(Map<K, V>);

impl<K: Key, V: Clone + 'static> Values<K, V> {
    pub fn iter(&self) -> impl Iterator<Item = V> + use<K, V> {
        self.0.entries().map(|(_, value)| value)
    }
}
