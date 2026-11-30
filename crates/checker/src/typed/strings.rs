//! The methods of strings.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StringMethod {
    IndexOf,
    Includes,
    StartsWith,
    EndsWith,
    Split,
    Trim,
    TrimStart,
    TrimEnd,
    ToUpperCase,
    ToLowerCase,
    Replace,
    ReplaceAll,
    Repeat,
    PadStart,
    PadEnd,
    CharCodeAt,
    CharAt,
    Substring,
    LastIndexOf,
    /// Only on the left of `??`.
    At,
    /// What `for ... of` and `...` find in a string. Not a method of JS.
    Characters,
}
