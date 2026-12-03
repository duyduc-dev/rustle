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
    /// The same, `split`, `match` and `search`, with a regular expression.
    ReplaceRegExp,
    ReplaceAllRegExp,
    SplitRegExp,
    Match,
    Search,
    Repeat,
    PadStart,
    PadEnd,
    CharCodeAt,
    /// With one argument: the user's own language rules.
    LocaleCompare,
    CharAt,
    Substring,
    LastIndexOf,
    At,
    /// What `for ... of` and `...` find in a string. Not a method of JS.
    Characters,
}
