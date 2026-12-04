//! `Record`, an object used as a dictionary: `Record<string, V>`,
//! `Record<number, V>` and `Record<"a" | "b", V>`. JavaScript keeps every key as
//! text, in the order they were added, except that the keys that are array indexes
//! come first, in numeric order: `Object.keys` lists them so.

use super::{Array, Map, Str};

/// Like an array or a map, a record is shared: cloning gives another handle.
#[derive(Clone)]
pub struct Record<V: Clone + 'static> {
    pub(crate) entries: Map<Str, V>,
}

impl<V: Clone + 'static> Default for Record<V> {
    fn default() -> Record<V> {
        Record::new()
    }
}

/// Is this key an array index such as `"0"` or `"42"` (no sign, no leading zero,
/// below 2^32 - 1)? JS lists those first, in numeric order.
fn index_of(key: &Str) -> Option<u32> {
    let units = key.units();
    let digits = !units.is_empty()
        && units.len() <= 10
        && units.iter().all(|unit| (0x30..=0x39).contains(unit));
    if !digits || (units.len() > 1 && units[0] == 0x30) {
        return None;
    }
    let number = units
        .iter()
        .fold(0u64, |sum, unit| sum * 10 + u64::from(unit - 0x30));
    u32::try_from(number).ok().filter(|n| *n != u32::MAX)
}

impl<V: Clone + 'static> Record<V> {
    /// `{}`
    pub fn new() -> Record<V> {
        Record {
            entries: Map::new(),
        }
    }

    /// `Object.fromEntries(pairs)`: a later pair replaces an earlier one.
    pub fn from_pairs(pairs: &Array<super::Tuple<(Str, V)>>) -> Record<V> {
        Record {
            entries: Map::from_pairs(pairs),
        }
    }

    /// Where the entries are kept, the same for every handle to this record.
    pub fn address(&self) -> usize {
        self.entries.address()
    }

    /// `record[key]`, with `None` where JS gives `undefined`.
    pub fn get(&self, key: &Str) -> Option<V> {
        self.entries.get(key)
    }

    /// `key in record`
    pub fn has(&self, key: &Str) -> bool {
        self.entries.has(key)
    }

    /// `record[key] = value`, which gives the record back.
    pub fn set(&self, key: Str, value: V) -> Record<V> {
        self.entries.set(key, value);
        self.clone()
    }

    /// `delete record[key]`
    pub fn delete(&self, key: &Str) -> bool {
        self.entries.delete(key)
    }

    /// The entries in the order they were added.
    pub fn added(&self) -> impl Iterator<Item = (Str, V)> + use<V> {
        self.entries.entries()
    }

    /// The entries as `Object.keys` order them: indexes ascending, then the
    /// other keys as they were added.
    fn in_object_order(&self) -> Vec<(Str, V)> {
        let (mut indexes, others): (Vec<_>, Vec<_>) = self
            .added()
            .map(|(key, value)| (index_of(&key), key, value))
            .partition(|(index, ..)| index.is_some());
        // A stable sort: only the indexes are moved.
        indexes.sort_by_key(|(index, ..)| *index);
        indexes
            .into_iter()
            .chain(others)
            .map(|(_, key, value)| (key, value))
            .collect()
    }

    /// `Object.keys(record)`
    pub fn object_keys(&self) -> Array<Str> {
        Array::from_vec(self.in_object_order().into_iter().map(|e| e.0).collect())
    }

    /// `Object.values(record)`
    pub fn object_values(&self) -> Array<V> {
        Array::from_vec(self.in_object_order().into_iter().map(|e| e.1).collect())
    }

    /// `Object.entries(record)` as a list of `[key, value]` pairs.
    pub fn object_entries_list(&self) -> Array<super::Tuple<(Str, V)>> {
        let pairs = self
            .in_object_order()
            .into_iter()
            .map(|(key, value)| super::Tuple::<(Str, V)>::new(key, value))
            .collect();
        Array::from_vec(pairs)
    }

    /// `Object.entries(record)`, to loop over.
    pub fn object_entries(&self) -> Vec<(Str, V)> {
        self.in_object_order()
    }
}
