//! What a `Map` is made of: entries in the order added, and where each key is.

use super::Key;
use super::hash::QuickHash;
use super::release;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

/// A removed entry leaves a gap, so that the others stay where a loop over them
/// expects them. Gaps are closed when there are many and no loop is running.
pub(crate) struct Table<K: Key, V: 'static> {
    pub(crate) entries: Vec<Option<(K, V)>>,
    places: HashMap<K::Hashed, usize, QuickHash>,
    /// How many loops over the entries are running.
    pub(crate) walkers: usize,
}

impl<K: Key, V: Clone + 'static> Table<K, V> {
    pub(crate) fn new() -> Table<K, V> {
        Table {
            entries: Vec::new(),
            places: HashMap::default(),
            walkers: 0,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.places.len()
    }

    pub(crate) fn get(&self, key: &K) -> Option<&V> {
        let place = *self.places.get(&key.hashed())?;
        self.entries[place].as_ref().map(|(_, value)| value)
    }

    /// Adds an entry, or changes its value where it is. Returns the old value,
    /// which the caller frees once the table is no longer borrowed.
    pub(crate) fn set(&mut self, key: K, value: V) -> Option<V> {
        let key = key.stored();
        // `entry` looks the key up once, whether it is there or not.
        match self.places.entry(key.hashed()) {
            Entry::Occupied(found) => {
                let (_, held) = self.entries[*found.get()].as_mut()?;
                Some(std::mem::replace(held, value))
            }
            Entry::Vacant(free) => {
                free.insert(self.entries.len());
                self.entries.push(Some((key, value)));
                None
            }
        }
    }

    pub(crate) fn remove(&mut self, key: &K) -> Option<(K, V)> {
        let place = self.places.remove(&key.hashed())?;
        let removed = self.entries[place].take();
        self.close_gaps();
        removed
    }

    /// Empties the table. Returns the entries, to be freed by the caller.
    pub(crate) fn clear(&mut self) -> Vec<Option<(K, V)>> {
        self.places.clear();
        if self.walkers == 0 {
            return std::mem::take(&mut self.entries);
        }
        // A running loop goes on from where it is, and sees what is added later.
        self.entries.iter_mut().map(Option::take).collect()
    }

    pub(crate) fn close_gaps(&mut self) {
        let gaps = self.entries.len() - self.places.len();
        if self.walkers > 0 || gaps <= self.places.len().max(8) {
            return;
        }
        self.entries.retain(Option::is_some);
        for (place, entry) in self.entries.iter().enumerate() {
            if let Some((key, _)) = entry {
                self.places.insert(key.hashed(), place);
            }
        }
    }
}

// A map may hold objects that hold maps, in a chain of any length. `release`
// frees them without calls nesting forever.
impl<K: Key, V: 'static> Drop for Table<K, V> {
    fn drop(&mut self) {
        for (key, value) in self.entries.drain(..).flatten() {
            release(key);
            release(value);
        }
    }
}
