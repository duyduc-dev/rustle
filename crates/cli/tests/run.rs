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
    compare(source, cases, &[]);
}

fn compare(source: &str, cases: &str, build_flags: &[&str]) {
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

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn semantics_match_js() {
    compare_with_js("tests/run/semantics.ts", "tests/run/semantics.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn nullable_matches_js_or_stops() {
    compare_with_js("tests/run/nullable.ts", "tests/run/nullable.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn endless_recursion_never_breaks_the_module() {
    compare_with_js("tests/run/overflow.ts", "tests/run/overflow.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn tagged_unions_match_js() {
    compare_with_js("tests/run/tagged.ts", "tests/run/tagged.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn unions_match_js_or_stop() {
    compare_with_js("tests/run/unions.ts", "tests/run/unions.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn closures_match_js_or_stop() {
    compare_with_js("tests/run/closures.ts", "tests/run/closures.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn remainder_matches_js() {
    compare_with_js("tests/run/remainder.ts", "tests/run/remainder.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn objects_match_js_or_stop() {
    compare_with_js("tests/run/objects.ts", "tests/run/objects.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn arrays_match_js_or_stop() {
    compare_with_js("tests/run/arrays.ts", "tests/run/arrays.cases.json");
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn strings_match_js_or_stop() {
    compare_with_js("tests/run/strings.ts", "tests/run/strings.cases.json");
}

/// Every name the JS loader declares must be refused as an export name. This
/// notices when a new wasm-bindgen version adds one.
#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn loader_names_cannot_be_exported() {
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("loader");
    std::fs::create_dir_all(&work_dir).unwrap();
    // Strings in and out make the loader declare many helpers. A listener in a
    // page needs some more.
    let programs = [
        (
            "loader",
            "export function f(s: string): string { return s; }\n",
        ),
        (
            "page",
            "export function f(s: string): string {\n\
             const e: HTMLElement = document.createElement(s);\n\
             e.addEventListener(\"click\", (): void => {});\n\
             e.addEventListener(\"keydown\", (k: KeyboardEvent): void => { f(k.key); });\n\
             const i: HTMLInputElement = document.createElement(\"input\");\n\
             i.checked = !i.checked;\n\
             i.value += e.getAttribute(s) ?? \"\";\n\
             i.remove();\n\
             return e.textContent;\n}\n",
        ),
    ];
    for (name, source) in programs {
        std::fs::write(work_dir.join(format!("{name}.ts")), source).unwrap();
        run(Command::new(env!("CARGO_BIN_EXE_tsrs"))
            .arg("build")
            .arg(format!("{name}.ts"))
            .current_dir(&work_dir));
        let loader = work_dir.join(format!("build/{name}/pkg/{name}.js"));
        check_loader_names(&std::fs::read_to_string(loader).unwrap());
    }
}

fn check_loader_names(loader: &str) {
    let mut checked = 0;
    for line in loader.lines() {
        // Top-level declarations are the ones that start in the first column.
        let line = line.strip_prefix("async ").unwrap_or(line);
        let Some((keyword, rest)) = line.split_once(' ') else {
            continue;
        };
        if !["function", "let", "const", "var", "class"].contains(&keyword) {
            continue;
        }
        let names = rest.split(['(', '=', ';']).next().unwrap();
        for name in names.split(',').map(str::trim) {
            // tsrs already refuses every name starting with `__`.
            if name.starts_with("__") {
                continue;
            }
            let source = format!("export function {name}(): void {{}}");
            assert!(
                tsrs_frontend::parse("t.ts", &source).is_err(),
                "the loader declares `{name}`: add it to RESERVED_EXPORTS"
            );
            checked += 1;
        }
    }
    assert!(checked > 10, "found only {checked} declarations");
}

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

/// A quick build is compiled differently, so the cases that depend on how the
/// code is compiled are run on it as well.
#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn quick_builds_match_js() {
    for name in ["overflow", "float_division", "integers", "semantics"] {
        compare(
            &format!("tests/run/{name}.ts"),
            &format!("tests/run/{name}.cases.json"),
            &["--quick"],
        );
    }
}

#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn float_division_matches_js() {
    compare_with_js(
        "tests/run/float_division.ts",
        "tests/run/float_division.cases.json",
    );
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
