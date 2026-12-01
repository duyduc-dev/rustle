//! The text of the files of a program, going in and coming out.

use crate::diagnostic::Diagnostic;

/// What reading one file gave.
#[derive(Debug)]
pub struct Found {
    /// The same for every path that leads to this file, so that each file is
    /// taken once.
    pub id: String,
    pub text: String,
}

/// The text of one file of a program, to show the lines that errors point at.
#[derive(Debug, Clone)]
pub struct SourceText {
    /// As errors name it.
    pub path: String,
    pub text: String,
}

/// An error that stopped the reading of a program, with the file it is in.
#[derive(Debug)]
pub struct Failure {
    pub error: Diagnostic,
    pub source: String,
}

impl Failure {
    /// The error with the line it points at.
    pub fn render(&self) -> String {
        self.error.render(&self.source)
    }
}
