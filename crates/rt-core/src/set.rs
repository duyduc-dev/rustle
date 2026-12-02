//! `Set`, a JavaScript set.

use super::Array;
use super::Key;
use super::Map;

/// A JavaScript `Set`: a map whose keys are all that matters.
#[derive(Clone)]
pub struct Set<T: Key> {
    // `()` is the empty value, which takes no room.
    pub(crate) members: Map<T, ()>,
}

impl<T: Key> Default for Set<T> {
    fn default() -> Set<T> {
        Set::new()
    }
}

impl<T: Key> Set<T> {
    /// `new Set()`
    pub fn new() -> Set<T> {
        Set {
            members: Map::new(),
        }
    }

    /// `new Set(array)`
    pub fn from_array(items: &Array<T>) -> Set<T> {
        let set = Set::new();
        for item in items.iter() {
            set.add(item);
        }
        set
    }

    pub fn address(&self) -> usize {
        self.members.address()
    }

    /// `set.size`
    pub fn size(&self) -> i32 {
        self.members.size()
    }

    /// `set.add(item)`, which returns the set.
    pub fn add(&self, item: T) -> Set<T> {
        self.members.set(item, ());
        self.clone()
    }

    /// `set.has(item)`
    pub fn has(&self, item: &T) -> bool {
        self.members.has(item)
    }

    /// `set.delete(item)`
    pub fn delete(&self, item: &T) -> bool {
        self.members.delete(item)
    }

    /// `set.clear()`
    pub fn clear(&self) {
        self.members.clear();
    }

    /// `for (const item of set)`
    pub fn iter(&self) -> impl Iterator<Item = T> + use<T> {
        self.members.entries().map(|(item, ())| item)
    }

    /// `set.forEach(f)`. As in JS, the callback is given the item twice.
    pub fn for_each<R>(&self, f: impl Fn(T, T) -> R) {
        for item in self.iter() {
            f(item.clone(), item);
        }
    }
}
