//! Pages and the server, in headless Chrome.

use super::run;
use std::path::Path;
use std::process::Command;

/// DOM programs in headless Chrome, against the same source run as plain JS.
#[test]
#[ignore = "needs wasm-pack, Node and Chrome: cargo test -- --ignored"]
fn page_matches_js_in_chrome() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dom");
    std::fs::create_dir_all(&work_dir).unwrap();
    for source in [
        "tests/dom/page.ts",
        "tests/dom/stops.ts",
        "tests/dom/cycles.ts",
        "tests/dom/rows.ts",
        "examples/counter.ts",
        "examples/todo.ts",
    ] {
        run(Command::new(env!("CARGO_BIN_EXE_tsrs"))
            .arg("build")
            .arg(root.join(source))
            .current_dir(&work_dir));
    }
    run(Command::new("node")
        .arg("--no-warnings")
        .arg(root.join("tests/dom/run.mjs"))
        .arg(&work_dir));
}

/// `tsrs serve` with edits to the file, watched in headless Chrome.
#[test]
#[ignore = "needs wasm-pack, Node and Chrome: cargo test -- --ignored"]
fn serve_rebuilds_and_reloads_the_page() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    run(Command::new("node")
        .arg("--no-warnings")
        .arg(root.join("tests/dom/serve.mjs"))
        .arg(env!("CARGO_BIN_EXE_tsrs"))
        .arg(Path::new(env!("CARGO_TARGET_TMPDIR")).join("serve")));
}
