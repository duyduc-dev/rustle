//! What `console` offers.

/// A method of `console`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConsoleMethod {
    Log,
    Error,
    Warn,
    Info,
    Debug,
    Trace,
    Dir,
    Dirxml,
    Table,
    Group,
    GroupCollapsed,
    GroupEnd,
    Time,
    TimeLog,
    TimeEnd,
    Count,
    CountReset,
    Assert,
    Clear,
    /// `JSON.stringify(value)` or `JSON.stringify(value, null, indent)`, which
    /// is made from a copy of the value, as printing is. It gives a text, and
    /// `console` has no method of this name.
    Stringify,
    /// `JSON.parse(text)`: what it makes is the type that is wanted where it is
    /// written, so the checker gives the expression that type.
    Parse,
    /// `structuredClone(value)`: the checker makes it `JSON.parse(JSON.stringify(value))`
    /// of the type of the value.
    Clone,
}

impl ConsoleMethod {
    pub fn from_name(name: &str) -> Option<ConsoleMethod> {
        use ConsoleMethod::*;
        Some(match name {
            "log" => Log,
            "error" => Error,
            "warn" => Warn,
            "info" => Info,
            "debug" => Debug,
            "trace" => Trace,
            "dir" => Dir,
            "dirxml" => Dirxml,
            "table" => Table,
            "group" => Group,
            "groupCollapsed" => GroupCollapsed,
            "groupEnd" => GroupEnd,
            "time" => Time,
            "timeLog" => TimeLog,
            "timeEnd" => TimeEnd,
            "count" => Count,
            "countReset" => CountReset,
            "assert" => Assert,
            "clear" => Clear,
            _ => return None,
        })
    }

    /// The name in JavaScript.
    pub fn name(self) -> &'static str {
        use ConsoleMethod::*;
        match self {
            Log => "log",
            Error => "error",
            Warn => "warn",
            Info => "info",
            Debug => "debug",
            Trace => "trace",
            Dir => "dir",
            Dirxml => "dirxml",
            Table => "table",
            Group => "group",
            GroupCollapsed => "groupCollapsed",
            GroupEnd => "groupEnd",
            Time => "time",
            TimeLog => "timeLog",
            TimeEnd => "timeEnd",
            Count => "count",
            CountReset => "countReset",
            Assert => "assert",
            Clear => "clear",
            Stringify => "stringify",
            Parse => "parse",
            Clone => "structuredClone",
        }
    }
}
