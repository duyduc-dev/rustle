//! The methods of maps and sets.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CollectionMethod {
    Size,
    Get,
    Has,
    Set,
    Add,
    /// `a.union(b)` and the other methods of two sets: a new set, or a yes/no.
    Union,
    Intersection,
    Difference,
    SymmetricDifference,
    IsSubsetOf,
    IsSupersetOf,
    IsDisjointFrom,
    Delete,
    Clear,
    /// `keys()` and `values()` are only looped over.
    Keys,
    Values,
    /// `map.entries()`: a list of `[key, value]` pairs.
    Entries,
    /// `Object.keys` and `Object.values` of a `Record`.
    ObjectKeys,
    /// `for (const k in record)`: the keys, of which a loop skips those deleted
    /// before their turn.
    InKeys,
    /// `for (const i in array)`: the indexes, as text.
    IndexKeys,
    ObjectValues,
    /// `Object.entries(record)` as a list of `[key, value]` pairs.
    ObjectEntries,
}
