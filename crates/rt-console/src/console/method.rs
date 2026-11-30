//! The methods of `console`.

/// A method, which JavaScript is told as a number: its place here and in the
/// list in `shim.rs`. A string would be converted on every call.
#[derive(Clone, Copy)]
pub enum Method {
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
}
