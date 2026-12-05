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
    /// Whether the last parameter is `...name: T[]`, which takes the arguments
    /// that are left.
    pub(crate) rest: bool,
    pub(crate) return_type: Type,
}

pub(crate) struct Checker {
    pub(crate) file: String,
    pub(crate) signatures: HashMap<String, Signature>,
    /// The generic functions, by name.
    pub(crate) generics: HashMap<String, ast::Function>,
    /// The copies of generic functions made so far, by name.
    pub(crate) instances: HashSet<String>,
    /// Copies that a call asked for and that are still to be checked.
    pub(crate) pending: Vec<ast::Function>,
    /// The types written at a method call (`b.map<string>(...)`) and where.
    pub(crate) explicit_types: Option<(tsrs_frontend::ast::Pos, Vec<Type>)>,
    /// Copies of generic methods that a call asked for, with their class.
    pub(crate) pending_methods: Vec<(String, ast::Method)>,
    /// The copies of generic methods already checked, by class.
    pub(crate) method_copies: HashMap<String, Vec<crate::typed::Function>>,
    /// The generic classes and interfaces, and the copies made of them.
    pub(crate) generic_types: ast::Generics,
    /// Copies of those made while checking, which are still to be checked.
    pub(crate) pending_types: Vec<ast::TypeDecl>,
    /// The hidden interface of each shape of an object literal with no type
    /// written (`objects/anonymous.rs`), by the fields as text.
    pub(crate) literal_shapes: HashMap<String, String>,
    /// Each of those and how it is written in a message: `{ a: number }`.
    pub(crate) shapes_written: Vec<(String, String)>,
    /// The types of the variables at the top of the file.
    pub(crate) globals: HashMap<String, Type>,
    /// The id each top-level variable is narrowed by (see `narrow::is_global_id`).
    pub(crate) global_ids: HashMap<String, BindingId>,
    /// Those that write no type and have no value yet, with whether each is a
    /// `const`.
    pub(crate) untyped_globals: HashMap<String, bool>,
    pub(crate) literal_globals: HashSet<String>,
    pub(crate) types: HashMap<String, objects::TypeInfo>,
    /// Does the program have a `try`? Without one, a thrown error stops it.
    pub(crate) uses_try: bool,
    /// The checks `instanceof` makes: the interface, and the class asked for.
    pub(crate) casts: std::collections::BTreeSet<(String, String)>,
    /// The enums, by their names in the program.
    pub(crate) enums: HashMap<String, tsrs_frontend::ast::EnumDecl>,
    pub(crate) errors: Vec<Diagnostic>,
    // The fields below describe the function being checked.
    pub(crate) function_name: String,
    pub(crate) return_type: Type,
    /// Set while the return type of an arrow function is still to be found.
    pub(crate) inferring: bool,
    pub(crate) variables: HashMap<BindingId, Type>,
    /// Variables whose value was wrong, so that their type is unknown: using them
    /// reports nothing more.
    pub(crate) failed: HashSet<BindingId>,
    /// Variables declared without a type.
    pub(crate) inferred_variables: HashSet<BindingId>,
    /// `const`s declared without a type as a literal text.
    pub(crate) literal_variables: HashSet<BindingId>,
    /// The loop counters that are kept as integers.
    pub(crate) counters: HashSet<BindingId>,
    pub(crate) reassigned: HashSet<BindingId>,
    /// `(record, key)` while the body of `for (const key in record)` is checked:
    /// `record[key]` is there.
    pub(crate) present_keys: Vec<(BindingId, BindingId)>,
    /// Set while the left side of `??` is checked: an element read there keeps
    /// its `undefined`, as it did before `present_keys`.
    pub(crate) reading_nullable: bool,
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

    pub(crate) fn forget_variables(&mut self) {
        self.failed.clear();
        self.inferred_variables.clear();
        self.literal_variables.clear();
        self.counters.clear();
    }

    /// Is this a variable whose type is unknown after an error?
    pub(crate) fn gave_up_on(&self, expr: &ast::Expr) -> bool {
        matches!(&expr.kind, ast::ExprKind::Variable { id, .. } if self.failed.contains(id))
    }

    /// Resets what is known about variables, for a new function body.
    pub(crate) fn enter(&mut self, function: &ast::Function) {
        self.function_name = format!("function `{}`", function.name);
        self.return_type = function.return_type.clone();
        self.inferring = false;
        self.reassigned = function.reassigned.clone();
        self.shared = &function.captured & &function.reassigned;
        self.assigned_by_closures = function.assigned_by_closures.clone();
        self.narrowed.clear();
        self.forget_variables();
        self.variables = function
            .params
            .iter()
            .map(|param| (param.id, param.ty.clone()))
            .collect();
        self.add_global_variables();
    }
}
