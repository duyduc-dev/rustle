//! Parses the files of a program with oxc and lowers them.

use oxc_allocator::Allocator;
use oxc_ast::ast as js;
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::ast::{self, Files, SourceFile};
use crate::diagnostic::{Diagnostic, LineIndex};
use crate::lower::{self, Script};
use crate::modules::{Failure, Found, Loaded, SourceText, load};

/// A program that has been read.
#[derive(Debug)]
pub struct Parsed {
    pub program: ast::Program,
    /// The text of each of its files.
    pub sources: Vec<SourceText>,
}

/// Parses a program of one file, which can import nothing. `file_name` is only
/// used in error messages and in the `// from file.ts:12` comments of the
/// generated code. Types are not checked.
///
/// Stops at the first error.
pub fn parse(file_name: &str, source: &str) -> Result<ast::Program, Diagnostic> {
    let read = |path: &str| {
        if path != file_name {
            return Err("there is only one file here".to_string());
        }
        Ok(Found {
            id: path.to_string(),
            text: source.to_string(),
        })
    };
    match parse_files(file_name, read) {
        Ok(parsed) => Ok(parsed.program),
        Err(failure) => Err(failure.error),
    }
}

/// Parses `entry` and every file it imports. `read` is given a path and says
/// what is there, or why it cannot be read. Types are not checked.
///
/// Stops at the first error.
pub fn parse_files(
    entry: &str,
    read: impl FnMut(&str) -> Result<Found, String>,
) -> Result<Parsed, Failure> {
    let loaded = load(entry, read)?;
    let program = lower_all(&loaded)?;
    let sources = loaded
        .modules
        .into_iter()
        .map(|module| SourceText {
            path: module.path,
            text: module.text,
        })
        .collect();
    Ok(Parsed { program, sources })
}

/// One file's syntax tree, with what turns places in it into lines.
pub(crate) fn parse_script<'a>(
    // oxc puts its whole syntax tree in this one memory region ("arena") and
    // frees it all at once. The tree cannot outlive it, so we copy what we need
    // into our own tree. `'a` says that the tree borrows from it.
    allocator: &'a Allocator,
    path: &str,
    source: &'a str,
    lines_before: usize,
) -> Result<(LineIndex, js::Program<'a>), Diagnostic> {
    let parsed = Parser::new(allocator, source, SourceType::ts()).parse();
    let positions = LineIndex::new(path, source, lines_before);
    if let Some(error) = parsed.diagnostics.first() {
        let offset = error.labels.iter().next().map_or(0, |label| label.offset());
        return Err(positions.diagnostic(offset as usize, error.message.to_string()));
    }
    let mut program = parsed.program;
    crate::private_names::rewrite(allocator, &mut program);
    if let Err(mistake) = crate::namespaces::rewrite(allocator, &mut program) {
        return Err(positions.diagnostic(mistake.offset as usize, mistake.message));
    }
    Ok((positions, program))
}

/// Joins the files into one program.
fn lower_all(loaded: &Loaded) -> Result<ast::Program, Failure> {
    let allocator = Allocator::default();
    let mut scripts = Vec::new();
    let mut files = Vec::new();
    let mut lines_before = 0;
    for module in &loaded.modules {
        let (positions, program) =
            parse_script(&allocator, &module.path, &module.text, lines_before)
                .expect("parsed without errors when it was read");
        files.push(SourceFile {
            path: module.path.clone(),
            name: module.name.clone(),
            lines_before,
        });
        lines_before += positions.line_count();
        scripts.push(Script {
            positions,
            targets: module.targets.clone(),
            runs: module.runs,
            program,
        });
    }
    let files = Files::new(files, loaded.entry);
    lower::lower(files, loaded.entry, scripts).map_err(|error| {
        // The error is in one of the files.
        let source = loaded
            .modules
            .iter()
            .find(|module| module.path == error.file)
            .map_or(String::new(), |module| module.text.clone());
        Failure { error, source }
    })
}
