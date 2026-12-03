//! The array methods that take no callback.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ListMethod {
    IndexOf,
    Includes,
    Join,
    Slice,
    Concat,
    Reverse,
    /// `sort()` with no function: the items compared as text.
    SortDefault,
    /// `splice(start, count, ...items)`
    Splice,
    LastIndexOf,
    /// An array of arrays made into one.
    Flat,
    At,
    /// `list[index]` where `undefined` is expected: `undefined` past the end.
    Lookup,
}
