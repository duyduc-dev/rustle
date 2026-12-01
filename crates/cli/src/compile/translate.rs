//! The source files to generated Rust, or the errors to show.

use tsrs_checker::typed::Program;
use tsrs_codegen::Generated;
use tsrs_frontend::{Diagnostic, SourceText};

use super::sources::Sources;

/// The checked program and the Rust made from it. `entry` is the path of the
/// file being built, as shown in errors.
pub fn translate(entry: &str, sources: &mut Sources) -> Result<(Program, Generated), String> {
    let parsed = tsrs_frontend::parse_files(entry, |path| sources.read(path))
        .map_err(|failure| failure.render())?;
    let program =
        tsrs_checker::check(&parsed.program).map_err(|errors| report(&errors, &parsed.sources))?;
    let generated = tsrs_codegen::generate(&program);
    Ok((program, generated))
}

/// All type errors as one block of text.
fn report(errors: &[Diagnostic], sources: &[SourceText]) -> String {
    let rendered = Diagnostic::render_files(errors, sources);
    let plural = if errors.len() == 1 { "" } else { "s" };
    format!(
        "{}\n\n{} error{plural}",
        rendered.join("\n\n"),
        errors.len()
    )
}
