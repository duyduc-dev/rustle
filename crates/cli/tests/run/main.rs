//! End to end: build with tsrs, then run the Wasm.
//!
//! Slow and needs wasm-pack, Node and (for the browser tests) Chrome, so these
//! only run when asked for: `cargo test -- --ignored`

mod browser;
mod loader;
mod programs;
mod warnings;

use std::path::Path;
use std::process::Command;

pub(crate) fn run(command: &mut Command) {
    let status = command.status().expect("cannot start the command");
    assert!(status.success(), "command failed: {command:?}");
}

/// `source` and `cases` are paths relative to the repository root.
pub(crate) fn compare_with_js(source: &str, cases: &str) {
    compare(source, cases, &[]);
}

pub(crate) fn compare(source: &str, cases: &str, build_flags: &[&str]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // A scratch folder that Cargo provides to integration tests. Builds with
    // flags get their own, so that they do not replace each other's results.
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(build_flags.concat());
    std::fs::create_dir_all(&work_dir).unwrap();
    let source = root.join(source);
    let name = source.file_stem().unwrap().to_str().unwrap();

    run(Command::new(env!("CARGO_BIN_EXE_tsrs"))
        .arg("build")
        .arg(&source)
        .args(build_flags)
        .current_dir(&work_dir));
    run(Command::new("node")
        .arg(root.join("tests/run/compare.mjs"))
        .arg(&source)
        .arg(work_dir.join("build").join(name).join("pkg"))
        .arg(root.join(cases)));
}
