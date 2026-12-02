//! `Error`, `RangeError` and `TypeError`: what `throw` throws and `catch` gets.
//! All three are one type here, as they have the same members in TypeScript.

use super::Str;

#[derive(Clone)]
pub struct Error {
    /// `"Error"`, `"RangeError"` or `"TypeError"`.
    pub name: &'static str,
    pub message: Str,
    /// The line of the generated Rust that made it, which a stop reports.
    pub line: u32,
}

impl Error {
    /// `new Error(message)`, and the same with another class.
    #[track_caller]
    pub fn new(name: &'static str, message: Str) -> Error {
        let line = std::panic::Location::caller().line();
        Error {
            name,
            message,
            line,
        }
    }

    /// `error.name`
    pub fn name(&self) -> Str {
        Str::new(self.name)
    }

    /// `error instanceof class`: every error is an `Error`, and the other two
    /// classes are told apart by name.
    pub fn is(&self, class: &str) -> bool {
        class == "Error" || self.name == class
    }
}
