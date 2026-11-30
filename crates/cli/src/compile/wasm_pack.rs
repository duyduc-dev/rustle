//! Compiling the generated crate with wasm-pack.

use std::io::{ErrorKind, IsTerminal};
use std::path::Path;
use std::process::{Command, Stdio};

use tsrs_codegen::Generated;

use super::options::{Mode, Output};
use super::paths::TARGET_DIR;
use crate::rustc;

/// Runs `wasm-pack build`, adding source lines to what `rustc` says. Returns
/// whether it succeeded.
pub fn wasm_pack(
    crate_dir: &Path,
    name: &str,
    source_file: &str,
    generated: &Generated,
    mode: Mode,
    output: Output,
) -> Result<bool, String> {
    let mut command = command(crate_dir, name, mode, output)?;
    let mut child = command.spawn().map_err(|error| match error.kind() {
        ErrorKind::NotFound => {
            "wasm-pack is not installed (try: brew install wasm-pack)".to_string()
        }
        _ => format!("cannot run wasm-pack: {error}"),
    })?;
    let messages = child.stderr.take().expect("stderr is piped");
    rustc::relay(messages, std::io::stderr(), name, source_file, generated)
        .map_err(|error| format!("cannot read the output of wasm-pack: {error}"))?;
    let status = child
        .wait()
        .map_err(|error| format!("cannot run wasm-pack: {error}"))?;
    Ok(status.success())
}

fn command(crate_dir: &Path, name: &str, mode: Mode, output: Output) -> Result<Command, String> {
    let target_dir = std::path::absolute(TARGET_DIR)
        .map_err(|error| format!("cannot resolve the build folder: {error}"))?;
    let mut command = Command::new("wasm-pack");
    if output == Output::Problems {
        // This quiets Cargo too. Errors are still shown.
        command.arg("--quiet");
    }
    command
        .arg("build")
        .arg(crate_dir)
        .args(["--target", "web", "--out-name", name]);
    if mode == Mode::Quick {
        command.args(["--profile", "quick", "--no-opt"]);
    }
    // Cargo only colors its messages when it writes to a terminal itself.
    if std::io::stderr().is_terminal() {
        command.env("CARGO_TERM_COLOR", "always");
    }
    command
        .env("CARGO_TARGET_DIR", target_dir)
        // Read here, to add source lines to what `rustc` says.
        .stderr(Stdio::piped());
    Ok(command)
}
