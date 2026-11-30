//! Lowers a whole file.

use crate::ast::Program;
use crate::diagnostic::LineIndex;
use crate::lower::BUILTINS;
use crate::lower::FunctionKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::lower::RESERVED_EXPORTS;
use crate::types::TypeSource;
use oxc_ast::ast::{self as js, Statement};
use oxc_span::GetSpan;
use std::collections::{HashMap, HashSet};

pub(crate) fn lower(
    file_name: &str,
    positions: LineIndex,
    program: &js::Program,
) -> Lowered<Program> {
    let mut lowerer = Lowerer {
        positions,
        function_names: BUILTINS.iter().map(|name| name.to_string()).collect(),
        types: HashMap::new(),
        in_class: false,
        scopes: Vec::new(),
        next_id: 0,
        reassigned: HashSet::new(),
        loop_depth: 0,
        switch_depth: 0,
        switch_count: 0,
        tags: HashMap::new(),
        pending_aliases: HashSet::new(),
        aliases: HashMap::new(),
        union_names: Vec::new(),
        waiting: std::cell::Cell::new(false),
        closures: Vec::new(),
        captured: HashSet::new(),
        assigned_by_closures: HashSet::new(),
        arrow_count: 0,
        uses_dom: std::cell::Cell::new(false),
    };

    if let Some(directive) = program.directives.first() {
        return Err(lowerer.error(directive.span, "directives are not supported"));
    }

    // First pass: collect the names of functions and types, so code can use one
    // declared later in the file.
    let mut declarations = Vec::new();
    let mut type_declarations = Vec::new();
    for statement in &program.body {
        let (function, exported) = match statement {
            Statement::FunctionDeclaration(function) => (function, false),
            Statement::TSInterfaceDeclaration(node) => {
                type_declarations.push(TypeSource::Interface(node));
                continue;
            }
            Statement::TSTypeAliasDeclaration(node) => {
                type_declarations.push(TypeSource::Alias(node));
                continue;
            }
            Statement::ClassDeclaration(node) => {
                type_declarations.push(TypeSource::Class(node));
                continue;
            }
            Statement::ExportDeclaration(export) => match &export.declaration {
                js::Declaration::FunctionDeclaration(function) => (function, true),
                // Types have no runtime value, so exporting one changes nothing.
                js::Declaration::TSInterfaceDeclaration(node) => {
                    type_declarations.push(TypeSource::Interface(node));
                    continue;
                }
                js::Declaration::TSTypeAliasDeclaration(node) => {
                    type_declarations.push(TypeSource::Alias(node));
                    continue;
                }
                js::Declaration::ClassDeclaration(node) => {
                    return Err(lowerer
                        .error(node.span, "classes cannot be exported to JavaScript yet")
                        .with_help("remove `export`, and export functions that use the class"));
                }
                other => {
                    return Err(
                        lowerer.error(other.span(), "only functions can be exported for now")
                    );
                }
            },
            other => {
                return Err(lowerer.error(
                    other.span(),
                    "only functions, interfaces and classes are allowed at the top level",
                ));
            }
        };
        let Some(id) = &function.id else {
            return Err(lowerer.error(function.span, "functions must have a name"));
        };
        let name = id.name.as_str();
        lowerer.check_name(name, id.span)?;
        // The loader's own names for listeners start with `wasm_bindgen_`.
        let used_by_loader = RESERVED_EXPORTS.contains(&name) || name.starts_with("wasm_bindgen_");
        if exported && used_by_loader {
            return Err(lowerer.error(
                id.span,
                format!("`{name}` is a reserved name and cannot be exported"),
            ));
        }
        if !lowerer.function_names.insert(name.to_string()) {
            return Err(lowerer.error(id.span, format!("function `{name}` is declared twice")));
        }
        declarations.push((function, name.to_string(), exported));
    }
    for source in &type_declarations {
        lowerer.register_type(source)?;
    }
    lowerer.resolve_aliases(&type_declarations)?;

    // Second pass: lower the members and bodies.
    let mut types = Vec::new();
    for source in &type_declarations {
        types.extend(lowerer.type_declaration(source)?);
    }
    let mut functions = Vec::new();
    for (function, name, exported) in declarations {
        functions.push(lowerer.function(function, name, exported, FunctionKind::Plain)?);
    }

    Ok(Program {
        file_name: file_name.to_string(),
        types,
        union_names: std::mem::take(&mut lowerer.union_names),
        functions,
        uses_dom: lowerer.uses_dom.get(),
    })
}
