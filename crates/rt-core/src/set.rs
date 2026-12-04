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

    /// `a.union(b)`: a new set with the items of `a`, then the new ones of `b`.
    pub fn union(&self, other: &Set<T>) -> Set<T> {
        let made = Set::new();
        for item in self.iter().chain(other.iter()) {
            made.add(item);
        }
        made
    }

    /// `a.intersection(b)`. As in JS, the smaller set is walked, so when `b` is the
    /// smaller one the result follows the order of `b`.
    pub fn intersection(&self, other: &Set<T>) -> Set<T> {
        let made = Set::new();
        if self.size() <= other.size() {
            for item in self.iter().filter(|item| other.has(item)) {
                made.add(item);
            }
        } else {
            for item in other.iter().filter(|item| self.has(item)) {
                made.add(item);
            }
        }
        made
    }

    /// `a.difference(b)`: the items of `a` that `b` does not have.
    pub fn difference(&self, other: &Set<T>) -> Set<T> {
        let made = Set::new();
        for item in self.iter().filter(|item| !other.has(item)) {
            made.add(item);
        }
        made
    }

    /// `a.symmetricDifference(b)`: what only one of them has, those of `a` first.
    pub fn symmetric_difference(&self, other: &Set<T>) -> Set<T> {
        let made = self.difference(other);
        for item in other.iter().filter(|item| !self.has(item)) {
            made.add(item);
        }
        made
    }

    /// `a.isSubsetOf(b)`
    pub fn is_subset_of(&self, other: &Set<T>) -> bool {
        self.size() <= other.size() && self.iter().all(|item| other.has(&item))
    }

    /// `a.isSupersetOf(b)`
    pub fn is_superset_of(&self, other: &Set<T>) -> bool {
        other.is_subset_of(self)
    }

    /// `a.isDisjointFrom(b)`
    pub fn is_disjoint_from(&self, other: &Set<T>) -> bool {
        !self.iter().any(|item| other.has(&item))
    }

    /// `set.entries()` as a list of `[item, item]` pairs.
    pub fn entries_list(&self) -> Array<super::Tuple<(T, T)>> {
        let pairs = self
            .iter()
            .map(|item| super::Tuple::<(T, T)>::new(item.clone(), item))
            .collect();
        Array::from_vec(pairs)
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
