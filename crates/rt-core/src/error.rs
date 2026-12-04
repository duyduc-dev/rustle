//! `Error` and its built-in kinds (`RangeError`, `TypeError`, `SyntaxError`, `EvalError`,
//! `URIError`): what `throw` throws and `catch` gets.
//! All three are one type here, as they have the same members in TypeScript.

use super::Str;
use std::any::Any;
use std::rc::Rc;

#[derive(Clone)]
pub struct Error {
    /// `"Error"`, `"RangeError"`, `"TypeError"`, `"SyntaxError"`, `"EvalError"` or `"URIError"`.
    pub name: &'static str,
    pub message: Str,
    /// The line of the generated Rust that made it, which a stop reports.
    pub line: u32,
    /// For an error made from an object of a class that extends `Error`: the
    /// object, which `instanceof` can ask for, and its `name` when it was thrown.
    pub payload: Option<Rc<dyn Any>>,
    pub custom_name: Option<Str>,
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
            payload: None,
            custom_name: None,
        }
    }

    /// The error that holds `object`, an object of a class that extends the
    /// built-in class `base`.
    #[track_caller]
    pub fn from_object<T: 'static>(
        base: &'static str,
        name: Str,
        message: Str,
        object: Rc<T>,
    ) -> Error {
        let line = std::panic::Location::caller().line();
        Error {
            name: base,
            message,
            line,
            payload: Some(object),
            custom_name: Some(name),
        }
    }

    /// The object of this class that the error holds, if it holds one.
    pub fn downcast<T: 'static>(&self) -> Option<Rc<T>> {
        self.payload.clone()?.downcast::<T>().ok()
    }

    /// `error.name`
    pub fn name(&self) -> Str {
        match &self.custom_name {
            Some(name) => name.clone(),
            None => Str::new(self.name),
        }
    }

    /// `error instanceof class`: every error is an `Error`, and the other two
    /// classes are told apart by name.
    pub fn is(&self, class: &str) -> bool {
        class == "Error" || self.name == class
    }
}
