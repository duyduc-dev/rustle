//! Source text to generated Rust, or the errors to show.

use tsrs_checker::typed::Program;
use tsrs_codegen::Generated;
use tsrs_frontend::Diagnostic;

/// The checked program and the Rust made from it. `file` is the path shown in
/// errors.
pub fn translate(file: &str, source: &str) -> Result<(Program, Generated), String> {
    let parsed = tsrs_frontend::parse(file, source).map_err(|error| error.render(source))?;
    let program = tsrs_checker::check(&parsed).map_err(|errors| report(&errors, source))?;
    let generated = tsrs_codegen::generate(&program);
    Ok((program, generated))
}

/// All type errors as one block of text.
fn report(errors: &[Diagnostic], source: &str) -> String {
    let rendered = Diagnostic::render_all(errors, source);
    let plural = if errors.len() == 1 { "" } else { "s" };
    format!(
        "{}\n\n{} error{plural}",
        rendered.join("\n\n"),
        errors.len()
    )
}
