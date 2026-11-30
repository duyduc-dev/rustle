//! Writing the files of the generated crate.

use std::fs;
use std::path::{Path, PathBuf};

use tsrs_codegen::Generated;

use super::manifest::manifest;
use super::runtime;

/// Writes the crate's Rust and manifest. Returns the path of the main Rust file.
pub fn write_crate(
    crate_dir: &Path,
    name: &str,
    source_file: &str,
    generated: &Generated,
) -> Result<PathBuf, String> {
    let source_dir = crate_dir.join("src");
    create_dir(&source_dir)?;
    let rust_path = source_dir.join(format!("{name}.rs"));
    write(&rust_path, &generated.rust)?;
    // Earlier versions of tsrs wrote each library as one file. Left behind, it
    // would clash with the folder of the same name.
    for old in ["__rt.rs", "__web.rs"] {
        // Usually there is no such file, which is fine.
        let _ = fs::remove_file(source_dir.join(old));
    }
    let libraries = [
        (generated.needs_runtime, runtime::CORE),
        (generated.needs_js_runtime, runtime::JS),
        (generated.needs_web, runtime::WEB),
        (generated.needs_console, runtime::CONSOLE),
    ];
    for (needed, files) in libraries {
        if !needed {
            continue;
        }
        for (path, text) in files {
            let path = source_dir.join(path);
            // Every path in the list is inside a folder.
            create_dir(path.parent().unwrap_or(&source_dir))?;
            write(&path, text)?;
        }
    }
    if generated.has_stops {
        let lines = &generated.source_lines;
        let (page, globals) = (generated.needs_web, generated.has_globals);
        let stops = tsrs_codegen::stops_module(name, source_file, lines, page, globals);
        write(&source_dir.join("__stops.rs"), &stops)?;
    }
    let manifest = manifest(name, generated);
    write(&crate_dir.join("Cargo.toml"), &manifest)?;
    Ok(rust_path)
}

fn create_dir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|error| format!("cannot create {}: {error}", path.display()))
}

pub fn write(path: &Path, content: &str) -> Result<(), String> {
    fs::write(path, content).map_err(|error| format!("cannot write {}: {error}", path.display()))
}
