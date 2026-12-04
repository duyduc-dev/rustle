//! End to end: build with tsrs, then run the Wasm.
//!
//! Slow and needs wasm-pack, Node and (for the browser tests) Chrome, so these
//! only run when asked for: `cargo test -- --ignored`

mod browser;
mod loader;
mod programs;
mod programs_middle;
mod programs_recent;
mod warnings;

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Builds in one folder share what Cargo compiles, which only one build at a
/// time may use. With a few folders, as many tests can build at once.
const FOLDERS: usize = 4;

pub(crate) fn run(command: &mut Command) {
    let status = command.status().expect("cannot start the command");
    assert!(status.success(), "command failed: {command:?}");
}

/// `source` and `cases` are paths relative to the repository root.
pub(crate) fn compare_with_js(source: &str, cases: &str) {
    compare(source, cases, &[]);
}

pub(crate) fn compare(source: &str, cases: &str, build_flags: &[&str]) {
    let (root, name, work_dir) = build(source, build_flags);
    run(Command::new("node")
        .arg(root.join("tests/run/compare.mjs"))
        .arg(root.join(source))
        .arg(work_dir.join("build").join(&name).join("pkg"))
        .arg(root.join(cases)));
}

/// Builds `source`, which is relative to the repository root. Gives the root, the
/// name of the program and the folder it was built in.
pub(crate) fn build(
    source: &str,
    build_flags: &[&str],
) -> (std::path::PathBuf, String, std::path::PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // Tests take the folders in turn. An atomic number can be changed by many
    // threads at once.
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let folder = NEXT.fetch_add(1, Ordering::Relaxed) % FOLDERS;
    // A scratch folder that Cargo provides to integration tests. Builds with
    // flags get their own, so that they do not replace each other's results.
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("run{folder}"))
        .join(build_flags.concat());
    std::fs::create_dir_all(&work_dir).unwrap();
    let source = root.join(source);
    let name = source.file_stem().unwrap().to_str().unwrap();

    let mut command = Command::new(env!("CARGO_BIN_EXE_tsrs"));
    command
        .arg("build")
        .arg(&source)
        .args(build_flags)
        .current_dir(&work_dir);
    run_build(&mut command);
    (root, name.to_string(), work_dir)
}

/// `run`, but once more if `wasm-opt` was not found. Builds that run at the same
/// time make `wasm-pack` fetch that tool into one shared folder, and one of them
/// can look before the other has finished: a flaw of the tool, not of tsrs.
fn run_build(command: &mut Command) {
    for attempt in 0..2 {
        let output = command.output().expect("cannot start the command");
        // The output is what the test would have shown anyway.
        print!("{}", String::from_utf8_lossy(&output.stdout));
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
        if output.status.success() {
            return;
        }
        let text = String::from_utf8_lossy(&output.stderr);
        let racing = text.contains("wasm-opt") && text.contains("No such file or directory");
        assert!(racing && attempt == 0, "command failed: {command:?}");
        eprintln!("wasm-opt was not there yet: building again");
    }
}
