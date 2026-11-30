//! What the checker knows while it works, and reporting errors.

use crate::narrow;
use crate::objects;
use std::collections::{HashMap, HashSet};
use tsrs_frontend::Diagnostic;
use tsrs_frontend::ast::{self, BindingId, Pos, Type};

/// What an assignment writes to.
pub(crate) enum Place {
    Variable(String),
    Element,
    Field(String),
}

/// What a call to a function must look like.
#[derive(Clone)]
pub(crate) struct Signature {
    pub(crate) params: Vec<Type>,
    /// For the last parameters, those with default values, the functions that
    /// work them out.
    pub(crate) defaults: Vec<String>,
    pub(crate) return_type: Type,
}

pub(crate) struct Checker {
    pub(crate) file: String,
    pub(crate) signatures: HashMap<String, Signature>,
    /// The types of the variables at the top of the file.
    pub(crate) globals: HashMap<String, Type>,
    pub(crate) types: HashMap<String, objects::TypeInfo>,
    pub(crate) errors: Vec<Diagnostic>,
    // The fields below describe the function being checked.
    pub(crate) function_name: String,
    pub(crate) return_type: Type,
    pub(crate) variables: HashMap<BindingId, Type>,
    pub(crate) reassigned: HashSet<BindingId>,
    /// Set inside the methods and constructor of a class.
    pub(crate) class: Option<String>,
    /// Set while checking a constructor.
    pub(crate) constructor: Option<objects::Construction>,
    /// What is known about variables at this point.
    pub(crate) narrowed: narrow::Narrowed,
    /// The `switch` statements found to always match a case.
    pub(crate) exhaustive: HashSet<usize>,
    /// For each other `switch`, the `kind`s it has no `case` for.
    pub(crate) unmatched: HashMap<usize, Vec<String>>,
    /// Variables kept in a shared cell: captured by a closure and assigned.
    pub(crate) shared: HashSet<BindingId>,
    /// Variables a closure assigns, which can therefore never be narrowed.
    pub(crate) assigned_by_closures: HashSet<BindingId>,
}

impl Checker {
    /// Records an error. Returns `None` so callers can write
    /// `return self.fail(...)`.
    pub(crate) fn fail<T>(&mut self, pos: Pos, message: impl Into<String>) -> Option<T> {
        self.errors.push(Diagnostic::new(&self.file, pos, message));
        None
    }

    pub(crate) fn fail_with_help<T>(
        &mut self,
        pos: Pos,
        message: impl Into<String>,
        help: impl Into<String>,
    ) -> Option<T> {
        self.errors
            .push(Diagnostic::new(&self.file, pos, message).with_help(help));
        None
    }

    /// Resets what is known about variables, for a new function body.
    pub(crate) fn enter(&mut self, function: &ast::Function) {
        self.function_name = format!("function `{}`", function.name);
        self.return_type = function.return_type.clone();
        self.reassigned = function.reassigned.clone();
        self.shared = &function.captured & &function.reassigned;
        self.assigned_by_closures = function.assigned_by_closures.clone();
        self.narrowed.clear();
        self.variables = function
            .params
            .iter()
            .map(|param| (param.id, param.ty.clone()))
            .collect();
    }
}
