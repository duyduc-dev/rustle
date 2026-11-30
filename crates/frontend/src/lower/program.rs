//! Lowers a whole file.

use crate::ast::Program;
use crate::diagnostic::LineIndex;
use crate::lower::{FunctionKind, Lowered, Lowerer};
use oxc_ast::ast as js;

pub(crate) fn lower(
    file_name: &str,
    positions: LineIndex,
    program: &js::Program,
) -> Lowered<Program> {
    let mut lowerer = Lowerer::new(positions);
    if let Some(directive) = program.directives.first() {
        return Err(lowerer.error(directive.span, "directives are not supported"));
    }

    // First pass: collect the names of functions and types.
    let found = lowerer.top_level(&program.body)?;
    for source in &found.types {
        lowerer.register_type(source)?;
    }
    lowerer.resolve_aliases(&found.types)?;

    // Second pass: lower the members, initial values and bodies. The variables
    // come first, since functions find all of them ready.
    let (globals, initializer) = lowerer.lower_globals(&found.globals)?;
    let mut types = Vec::new();
    for source in &found.types {
        types.extend(lowerer.type_declaration(source)?);
    }
    let mut functions = Vec::new();
    for declared in found.functions {
        functions.push(lowerer.function(
            declared.function,
            declared.name,
            declared.exported,
            FunctionKind::Plain,
        )?);
    }

    functions.append(&mut lowerer.default_functions);

    Ok(Program {
        file_name: file_name.to_string(),
        types,
        union_names: std::mem::take(&mut lowerer.union_names),
        functions,
        globals,
        initializer,
        uses_dom: lowerer.uses_dom.get(),
    })
}
