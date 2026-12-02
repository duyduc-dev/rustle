//! Checks a whole program: its types and functions.

use crate::narrow;
use crate::objects;
use crate::state::Checker;
use crate::typed;
use std::collections::{HashMap, HashSet};
use tsrs_frontend::Diagnostic;
use tsrs_frontend::ast::{self, Annotation, Type};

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
        generics: program
            .generics
            .iter()
            .map(|function| (function.name.clone(), function.clone()))
            .collect(),
        instances: HashSet::new(),
        pending: Vec::new(),
        uses_try: false,
        enums: program
            .enums
            .iter()
            .map(|declared| (declared.name.clone(), declared.clone()))
            .collect(),
        globals: HashMap::new(),
        global_ids: HashMap::new(),
        untyped_globals: HashMap::new(),
        literal_globals: HashSet::new(),
        failed: HashSet::new(),
        inferred_variables: HashSet::new(),
        literal_variables: HashSet::new(),
        counters: HashSet::new(),
        types: objects::type_infos(&program.types),
        errors: Vec::new(),
        function_name: String::new(),
        return_type: Type::Void,
        inferring: false,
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

    for global in &program.globals {
        match &global.ty {
            Annotation::Written(ty) => {
                checker.declare_global(&global.name, ty.clone());
            }
            Annotation::FromValue { constant } => {
                checker
                    .untyped_globals
                    .insert(global.name.clone(), *constant);
            }
        }
    }

    // The first values come before everything else: a variable that writes no
    // type gets one from its value.
    let initializer = program
        .initializer
        .as_ref()
        .map(|function| checker.function(function));
    // Never run, so there is nothing to generate for it.
    if let Some(function) = &program.unrun {
        checker.function(function);
    }
    let types = program
        .types
        .iter()
        .map(|declaration| checker.type_declaration(declaration))
        .collect();
    let mut functions: Vec<typed::Function> = program
        .functions
        .iter()
        .map(|function| checker.function(function))
        .collect();
    // The copies of generic functions that calls asked for. Checking one can ask
    // for more.
    while let Some(copy) = checker.pending.pop() {
        functions.push(checker.function(&copy));
    }

    if checker.errors.is_empty() {
        Ok(typed::Program {
            files: program.files.clone(),
            aliased: program.aliased.clone(),
            renamed: program.renamed.clone(),
            union_names: program.union_names.clone(),
            enums: program.enums.clone(),
            types,
            functions,
            globals: program
                .globals
                .iter()
                // Without errors, each has its type by now.
                .map(|global| (global.name.clone(), checker.globals[&global.name].clone()))
                .collect(),
            initializer,
            uses_dom: program.uses_dom,
            uses_try: checker.uses_try,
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
