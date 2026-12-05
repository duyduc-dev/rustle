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
        generic_types: program.generic_types.clone(),
        pending_types: Vec::new(),
        literal_shapes: HashMap::new(),
        shapes_written: Vec::new(),
        explicit_types: None,
        pending_methods: Vec::new(),
        method_copies: HashMap::new(),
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
        casts: Default::default(),
        errors: Vec::new(),
        function_name: String::new(),
        return_type: Type::Void,
        inferring: false,
        variables: HashMap::new(),
        reassigned: HashSet::new(),
        present_keys: Vec::new(),
        reading_nullable: false,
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
    let mut types: Vec<typed::TypeDecl> = program
        .types
        .iter()
        .filter_map(|declaration| {
            // A copy whose types do not fit its constraints is not checked.
            if checker.bounds_hold(&declaration.name) {
                Some(checker.type_declaration(declaration))
            } else {
                None
            }
        })
        .collect();
    let mut functions: Vec<typed::Function> = program
        .functions
        .iter()
        .map(|function| checker.function(function))
        .collect();
    // The copies of generic functions that calls asked for, and of the generic
    // types they named. Checking one can ask for more of either.
    loop {
        if let Some(copy) = checker.pending.pop() {
            functions.push(checker.function(&copy));
        } else if let Some((class, method)) = checker.pending_methods.pop() {
            checker.class = Some(class.clone());
            let done = checker.function(&method.function);
            checker.class = None;
            checker.method_copies.entry(class).or_default().push(done);
        } else if let Some(declaration) = checker.pending_types.pop() {
            if checker.bounds_hold(&declaration.name) {
                types.push(checker.type_declaration(&declaration));
            }
        } else {
            break;
        }
    }
    for declaration in &mut types {
        if let Some(copies) = checker.method_copies.remove(&declaration.name) {
            declaration.methods.extend(copies);
        }
    }
    if let Some((written, pos)) = checker.generic_types.bad_key.clone() {
        let message = format!(
            "`{written}` cannot be made: a key of a `Map` or a member of a `Set` must be a \
             string, a number, a boolean or an object"
        );
        checker.fail::<()>(pos, message);
    }
    if let Some((name, pos)) = checker.generic_types.overflowed.clone() {
        let message = format!("`{name}` asks for more and more copies of itself");
        checker.fail::<()>(pos, message);
    }

    if checker.errors.is_empty() {
        Ok(typed::Program {
            files: program.files.clone(),
            aliased: program.aliased.clone(),
            renamed: with_copies(program, &checker.all_written()),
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
            casts: checker.casts.into_iter().collect(),
        })
    } else {
        let written = checker.all_written();
        Err(placed(checker.errors, program, &written))
    }
}

/// The errors in order, each with its file and its line within that file.
fn placed(
    mut errors: Vec<Diagnostic>,
    program: &ast::Program,
    // Each copy of a generic type, and how it is written: `Box<number>`.
    written: &[(String, String)],
) -> Vec<Diagnostic> {
    let renamed = with_copies(program, written);
    errors.sort_by_key(|error| (error.line, error.column));
    for error in &mut errors {
        let (file, line) = program.files.place(error.line);
        error.file = file.path.clone();
        error.line = line;
        renamed.restore(error);
    }
    errors
}

/// The names the frontend made up, and those of the copies of generic types made
/// while checking.
fn with_copies(program: &ast::Program, written: &[(String, String)]) -> ast::Renamed {
    let mut renamed = program.renamed.clone();
    for (made, as_written) in written {
        renamed.add_member(made.clone(), as_written.clone(), String::new());
    }
    renamed
}

impl Checker {
    /// The made-up names the checker gave, and how each is written: the copies of
    /// generic types and the shapes of object literals.
    fn all_written(&self) -> Vec<(String, String)> {
        let mut all = self.generic_types.written().to_vec();
        all.extend(self.shapes_written.iter().cloned());
        all
    }
}
