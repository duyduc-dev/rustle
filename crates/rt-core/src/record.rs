//! `Object.keys` and `Object.values` of a `Record<string, V>`, in the order JS uses.

use super::{Array, Map, Str};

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

impl<V: Clone + 'static> Map<Str, V> {
    /// The entries as `Object.keys` order them: indexes ascending, then the
    /// other keys as they were added.
    fn in_object_order(&self) -> Vec<(Str, V)> {
        let (mut indexes, others): (Vec<_>, Vec<_>) = self
            .entries()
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
}
