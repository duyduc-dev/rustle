//! Checks a whole file: its types and functions.

use crate::narrow;
use crate::objects;
use crate::state::Checker;
use crate::state::Signature;
use crate::typed;
use std::collections::{HashMap, HashSet};
use tsrs_frontend::Diagnostic;
use tsrs_frontend::ast::{self, Type};

/// Checks a whole file. On failure, returns every type error, in source order.
pub fn check(program: &ast::Program) -> Result<typed::Program, Vec<Diagnostic>> {
    let signatures = program
        .functions
        .iter()
        .map(|function| {
            let signature = Signature {
                params: function
                    .params
                    .iter()
                    .map(|param| param.ty.clone())
                    .collect(),
                return_type: function.return_type.clone(),
            };
            (function.name.clone(), signature)
        })
        .collect();
    let mut checker = Checker {
        file: program.file_name.clone(),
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

    if checker.errors.is_empty() {
        Ok(typed::Program {
            file_name: program.file_name.clone(),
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
        checker
            .errors
            .sort_by_key(|error| (error.line, error.column));
        Err(checker.errors)
    }
}
