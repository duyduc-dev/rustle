//! End to end: build with tsrs, then compare the Wasm against plain JS in Node.
//!
//! Slow and needs wasm-pack and Node, so it only runs when asked for:
//! `cargo test -- --ignored`

use std::path::Path;
use std::process::Command;

fn run(command: &mut Command) {
    let status = command.status().expect("cannot start the command");
    assert!(status.success(), "command failed: {command:?}");
}

/// `source` and `cases` are paths relative to the repository root.
fn compare_with_js(source: &str, cases: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // A scratch folder that Cargo provides to integration tests.
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = root.join(source);
    let name = source.file_stem().unwrap().to_str().unwrap();

    run(Command::new(env!("CARGO_BIN_EXE_tsrs"))
        .arg("build")
        .arg(&source)
        .current_dir(work_dir));
    run(Command::new("node")
        .arg(root.join("tests/run/compare.mjs"))
        .arg(&source)
        .arg(work_dir.join("build").join(name).join("pkg"))
        .arg(root.join(cases)));
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn semantics_match_js() {
    compare_with_js("tests/run/semantics.ts", "tests/run/semantics.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn integers_match_js_or_stop() {
    compare_with_js("tests/run/integers.ts", "tests/run/integers.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn fib_example_matches_js() {
    compare_with_js("examples/fib.ts", "tests/run/fib.cases.json");
}
