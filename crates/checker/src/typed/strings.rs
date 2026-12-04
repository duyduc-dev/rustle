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
    /// The same with a function that is given the match and gives its replacement.
    ReplaceRegExpWith,
    ReplaceAllRegExpWith,
    SplitRegExp,
    Match,
    /// `regexp.exec(text)`, written with the text first.
    Exec,
    /// `text.matchAll(regexp)`: every match with its groups.
    MatchAll,
    Search,
    Repeat,
    PadStart,
    PadEnd,
    CharCodeAt,
    /// `undefined` (written `None`) where there is no code unit.
    CodePointAt,
    /// With one argument: the user's own language rules.
    LocaleCompare,
    CharAt,
    Substring,
    Substr,
    LastIndexOf,
    At,
    /// What `for ... of` and `...` find in a string. Not a method of JS.
    Characters,
}
