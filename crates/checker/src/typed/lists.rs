//! The array methods that take no callback.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ListMethod {
    IndexOf,
    Includes,
    Join,
    Slice,
    Concat,
    Reverse,
    /// `fill(value, start, end)`: every slot holds the same value.
    Fill,
    /// `sort()` with no function: the items compared as text.
    SortDefault,
    /// `splice(start, count, ...items)`
    Splice,
    LastIndexOf,
    /// `toSpliced(start, count, ...items)`: `Splice` on a copy.
    ToSpliced,
    /// `with(index, value)`: a copy with one item replaced.
    With,
    /// An array of arrays made into one.
    Flat,
    At,
    /// `list[index]` where `undefined` is expected: `undefined` past the end.
    Lookup,
    /// `list.length = n`: cuts the list short.
    SetLength,
    /// `a.keys()`: the indexes, as a list.
    Keys,
    /// `a.entries()`: a list of `[index, item]` pairs.
    Entries,
}
