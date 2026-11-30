//! Writes one file: its header, types, functions and helpers.

use crate::generator::Generator;
use crate::needs::Need;
use crate::program::{Generated, take_marks};
use std::path::Path;
use tsrs_checker::typed::Program;

pub fn generate(program: &Program) -> Generated {
    // Comments name the file without its folders.
    let file_name = Path::new(&program.file_name)
        .file_name()
        .map_or(program.file_name.clone(), |name| {
            name.to_string_lossy().into_owned()
        });
    let mut generator = Generator::new(program, file_name);

    generator.opening();
    let header_end = generator.out.len();
    let has_exports = program.functions.iter().any(|function| function.exported);
    let has_globals = !program.globals.is_empty();
    if has_exports {
        generator.line("");
        generator.line("use wasm_bindgen::prelude::*;");
    }
    // Which unions exist is only known once the rest has been written.
    let unions_at = generator.out.len();
    for declaration in &program.types {
        generator.line("");
        generator.type_declaration(declaration);
    }
    generator.globals(program);
    for function in program.initializer.iter().chain(&program.functions) {
        generator.line("");
        generator.function(function);
    }
    // Source line 0 does not exist: it marks where the helpers start.
    generator.mark(0);
    generator.helper_functions();
    if generator.has(Need::Console) {
        generator.console_impls(program);
    }
    let unions = generator.union_declarations();
    // The browser runtime works with strings.
    if generator.uses_dom {
        generator.need(Need::Str);
    }
    // Before the header, which is higher up: this position stays right.
    generator.out.insert_str(unions_at, &unions);
    // Giving the variables their first values is the business of `__stops`.
    let has_stops = has_exports || has_globals;
    let header = generator.imports(has_stops);
    generator.out.insert_str(header_end, &header);
    finish(generator, has_stops)
}

/// Takes the line marks out of the text.
fn finish(generator: Generator, has_stops: bool) -> Generated {
    let (rust, mut source_lines) = take_marks(&generator.out);
    let helpers_line = source_lines
        .iter()
        .find(|&&(_, source)| source == 0)
        .map_or(u32::MAX, |&(line, _)| line);
    source_lines.retain(|&(_, source)| source != 0);
    Generated {
        rust,
        needs_runtime: generator.needs_runtime(),
        needs_web: generator.uses_dom,
        needs_js: generator.needs_js_runtime()
            || generator.has(Need::Js)
            || generator.has(Need::Console),
        needs_js_runtime: generator.needs_js_runtime(),
        needs_console: generator.has(Need::Console),
        has_stops,
        has_globals: generator.has(Need::Globals),
        source_lines,
        helpers_line,
    }
}
