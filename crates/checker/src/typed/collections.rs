//! The methods of maps and sets.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CollectionMethod {
    Size,
    Get,
    Has,
    Set,
    Add,
    Delete,
    Clear,
    /// `keys()` and `values()` are only looped over.
    Keys,
    Values,
    /// `Object.keys` and `Object.values` of a `Record`.
    ObjectKeys,
    /// `for (const i in array)`: the indexes, as text.
    IndexKeys,
    ObjectValues,
}
