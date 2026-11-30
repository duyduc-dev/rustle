//! The `tsrs` command line tool.

use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use tsrs_checker::type_name;
use tsrs_checker::typed::{Function, Program, Type};
use tsrs_frontend::Diagnostic;

const USAGE: &str = "usage: tsrs build <file.ts>";

// `include_str!` copies a file's text into the compiled program.
const PAGE_TEMPLATE: &str = include_str!("page.html");

/// The runtime libraries, copied into crates that use them.
const RUNTIME: &str = include_str!("../../rt-core/src/lib.rs");
const WEB_RUNTIME: &str = include_str!("../../rt-web/src/web.rs");

// Versions used by generated crates. Keep them in step with the workspace
// `Cargo.toml`, and the `web-sys` features too.
const WASM_BINDGEN_VERSION: &str = "0.2.130";
const JS_SYS_VERSION: &str = "0.3.107";
const RYU_JS_VERSION: &str = "1.0.4";
const WEB_SYS_VERSION: &str = "0.3.107";

fn main() -> ExitCode {
    // The first argument is the program's own path, so skip it.
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, file] if command == "build" => match build(Path::new(file)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("{message}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Translates `file.ts` into a Rust crate in `build/file/`, then compiles it to
/// Wasm with wasm-pack.
fn build(source_path: &Path) -> Result<(), String> {
    let source = fs::read_to_string(source_path)
        .map_err(|error| format!("cannot read {}: {error}", source_path.display()))?;
    let (Some(file_name), Some(stem)) = (source_path.file_name(), source_path.file_stem()) else {
        return Err(format!("{} is not a file", source_path.display()));
    };
    let name = output_name(&stem.to_string_lossy());
    if name.starts_with("__") {
        return Err("a source file name cannot start with `__`".to_string());
    }

    // Errors are reported with the path as typed, so editors can open it.
    let parsed = tsrs_frontend::parse(&source_path.to_string_lossy(), &source)
        .map_err(|error| error.render(&source))?;
    let program = tsrs_checker::check(&parsed).map_err(|errors| report(&errors, &source))?;
    let generated = tsrs_codegen::generate(&program);

    let crate_dir = PathBuf::from("build").join(&name);
    let source_dir = crate_dir.join("src");
    fs::create_dir_all(&source_dir)
        .map_err(|error| format!("cannot create {}: {error}", source_dir.display()))?;
    let rust_path = source_dir.join(format!("{name}.rs"));
    write(&rust_path, &generated.rust)?;
    if generated.needs_runtime {
        write(&source_dir.join("__rt.rs"), RUNTIME)?;
    }
    if generated.needs_web {
        write(&source_dir.join("__web.rs"), WEB_RUNTIME)?;
    }
    if let Some(lines) = &generated.stop_lines {
        let source_file = file_name.to_string_lossy();
        let stops = tsrs_codegen::stops_module(&name, &source_file, lines, generated.needs_web);
        write(&source_dir.join("__stops.rs"), &stops)?;
    }
    write(
        &crate_dir.join("Cargo.toml"),
        &manifest(&name, generated.needs_runtime, generated.needs_web),
    )?;
    write(&crate_dir.join("index.html"), &page(&program, &name))?;
    println!("generated {}", rust_path.display());

    // Every generated crate has the same package name, so two of them must not
    // share a target folder, even if the user has set CARGO_TARGET_DIR.
    let target_dir = std::path::absolute(crate_dir.join("target"))
        .map_err(|error| format!("cannot resolve the build folder: {error}"))?;

    let status = Command::new("wasm-pack")
        .arg("build")
        .arg(&crate_dir)
        .args(["--target", "web", "--out-name", &name])
        .env("CARGO_TARGET_DIR", target_dir)
        .status()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => {
                "wasm-pack is not installed (try: brew install wasm-pack)".to_string()
            }
            _ => format!("cannot run wasm-pack: {error}"),
        })?;
    if !status.success() {
        return Err(format!(
            "wasm-pack failed. If rustc rejected {}, that is a bug in tsrs: please \
             keep the source file that caused it.",
            rust_path.display()
        ));
    }

    println!();
    println!("built {}", crate_dir.join("pkg").display());
    println!("run it:");
    println!(
        "  python3 -m http.server 8080 --bind 127.0.0.1 --directory {}",
        crate_dir.display()
    );
    println!("  open http://127.0.0.1:8080");
    Ok(())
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

fn write(path: &Path, content: &str) -> Result<(), String> {
    fs::write(path, content).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// A file stem reduced to characters that are safe in file names and URLs.
fn output_name(stem: &str) -> String {
    stem.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// The `Cargo.toml` of the generated crate.
fn manifest(name: &str, needs_runtime: bool, needs_web: bool) -> String {
    let web_dependencies = if needs_web {
        format!(
            "web-sys = {{ version = \"={WEB_SYS_VERSION}\", features = \
             [\"Document\", \"Element\", \"Node\", \"Window\"] }}\n"
        )
    } else {
        String::new()
    };
    let runtime_dependencies = if needs_runtime {
        format!("js-sys = \"={JS_SYS_VERSION}\"\nryu-js = \"={RYU_JS_VERSION}\"\n")
    } else {
        String::new()
    };
    // `r#"..."#` is a raw string: quotes inside need no escaping.
    format!(
        r#"# Generated by tsrs. Do not edit.
[package]
name = "tsrs-app"
version = "0.0.0"
edition = "2024"
publish = false

[lib]
path = "src/{name}.rs"
crate-type = ["cdylib"]

[dependencies]
wasm-bindgen = "={WASM_BINDGEN_VERSION}"
{runtime_dependencies}{web_dependencies}
# Favor speed over compile time.
[profile.release]
# `i32` arithmetic stops with an error instead of silently wrapping around.
overflow-checks = true
opt-level = 3
lto = true
codegen-units = 1

# Marks this as its own workspace, independent of any surrounding one.
[workspace]
"#
    )
}

/// A page with one small form per exported function. A program that uses the DOM
/// and exports `main(): void` has `main` run when the page loads instead.
fn page(program: &Program, name: &str) -> String {
    let starts = |function: &&Function| {
        program.uses_dom
            && function.name == "main"
            && function.params.is_empty()
            && function.return_type == Type::Void
    };
    let runs_main = program.functions.iter().any(|f| f.exported && starts(&f));
    // Names are checked to be ASCII letters, digits and `_`, so they need no
    // escaping inside these JS strings.
    let functions: Vec<String> = program
        .functions
        .iter()
        .filter(|function| function.exported && !starts(function))
        .map(|function| {
            let params: Vec<String> = function
                .params
                .iter()
                .map(|param| {
                    format!(
                        r#"{{ name: "{}", type: "{}" }}"#,
                        param.name,
                        type_name(&param.ty)
                    )
                })
                .collect();
            format!(
                r#"{{ name: "{}", params: [{}], returns: "{}" }}"#,
                function.name,
                params.join(", "),
                type_name(&function.return_type)
            )
        })
        .collect();

    PAGE_TEMPLATE
        .replace("__MODULE__", name)
        .replace("/*__RUNS_MAIN__*/false", &runs_main.to_string())
        .replace("/*__FUNCTIONS__*/", &functions.join(",\n        "))
}
