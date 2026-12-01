//! Checks a whole program: its types and functions.

use crate::narrow;
use crate::objects;
use crate::state::Checker;
use crate::typed;
use std::collections::{HashMap, HashSet};
use tsrs_frontend::Diagnostic;
use tsrs_frontend::ast::{self, Type};

/// Checks a whole program. On failure, returns every type error, file by file and
/// in source order.
pub fn check(program: &ast::Program) -> Result<typed::Program, Vec<Diagnostic>> {
    let signatures = program
        .functions
        .iter()
        .map(|function| (function.name.clone(), objects::signature_of(function)))
        .collect();
    let mut checker = Checker {
        // Set when the errors are returned, once their lines say which file.
        file: String::new(),
        signatures,
        globals: program
            .globals
            .iter()
            .map(|global| (global.name.clone(), global.ty.clone()))
            .collect(),
        types: objects::type_infos(&program.types),
        errors: Vec::new(),
        function_name: String::new(),
        return_type: Type::Void,
        variables: HashMap::new(),
        reassigned: HashSet::new(),
        class: None,
        constructor: None,
        narrowed: narrow::Narrowed::new(),
        exhaustive: HashSet::new(),
        unmatched: HashMap::new(),
        shared: HashSet::new(),
        assigned_by_closures: HashSet::new(),
    };

    let types = program
        .types
        .iter()
        .map(|declaration| checker.type_declaration(declaration))
        .collect();
    let initializer = program
        .initializer
        .as_ref()
        .map(|function| checker.function(function));
    let functions = program
        .functions
        .iter()
        .map(|function| checker.function(function))
        .collect();
    // Never run, so there is nothing to generate for it.
    if let Some(function) = &program.unrun {
        checker.function(function);
    }

    if checker.errors.is_empty() {
        Ok(typed::Program {
            files: program.files.clone(),
            aliased: program.aliased.clone(),
            renamed: program.renamed.clone(),
            union_names: program.union_names.clone(),
            types,
            functions,
            globals: program
                .globals
                .iter()
                .map(|global| (global.name.clone(), global.ty.clone()))
                .collect(),
            initializer,
            uses_dom: program.uses_dom,
        })
    } else {
        Err(placed(checker.errors, program))
    }
}

/// The errors in order, each with its file and its line within that file.
fn placed(mut errors: Vec<Diagnostic>, program: &ast::Program) -> Vec<Diagnostic> {
    errors.sort_by_key(|error| (error.line, error.column));
    for error in &mut errors {
        let (file, line) = program.files.place(error.line);
        error.file = file.path.clone();
        error.line = line;
        program.renamed.restore(error);
    }
    errors
}
