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
}
