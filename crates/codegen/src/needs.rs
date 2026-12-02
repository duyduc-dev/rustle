//! What the generated file turns out to need. The code written marks these, and
//! the top and the end of the file are written from them.

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Need {
    // Types of the runtime library.
    Array,
    Captured,
    Chained,
    Error,
    Field,
    /// The variables at the top of the file.
    Globals,
    Map,
    Record,
    Set,
    Str,
    Tuple,
    /// V8's math, in `__rt::v8_math`.
    V8Math,
    /// The cycle collector, in `__rt`.
    Gc,
    // Imports from Rust's own library.
    Cell,
    Rc,
    // Helper functions at the end of the file.
    Div,
    ExactI32,
    JsBoolean,
    JsNumber,
    OneOf,
    Rem,
    /// `__whole_rem`, `%` on integers.
    WholeRem,
    Rethrow,
    /// `__js_error`: an `Error` made into the exception that JavaScript gets.
    JsError,
    Same,
    Throw,
    ToI32,
    /// The runtime's `__js`, which passes strings to JavaScript.
    JsRuntime,
    /// The runtime's `__console`.
    Console,
    /// A `? :` or a cast somewhere, which is written in parentheses.
    Parens,
    /// Calls to JavaScript through `js_sys`.
    Js,
}
