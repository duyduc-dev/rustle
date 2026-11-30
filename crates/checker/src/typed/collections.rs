//! The methods of maps and sets.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CollectionMethod {
    Size,
    /// Only on the left of `??`.
    Get,
    Has,
    Set,
    Add,
    Delete,
    Clear,
    /// `keys()` and `values()` are only looped over.
    Keys,
    Values,
}
