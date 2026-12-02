//! Writing the files of the generated crate.

use std::fs;
use std::path::{Path, PathBuf};

use tsrs_codegen::Generated;

use super::manifest::manifest;
use super::runtime;

/// Writes the crate's Rust and manifest. Returns the path of the main Rust file.
pub fn write_crate(crate_dir: &Path, name: &str, generated: &Generated) -> Result<PathBuf, String> {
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
    clear_libraries(&source_dir);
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
        let stops = tsrs_codegen::stops_module(name, &generated.files, lines, page, globals);
        write(&source_dir.join("__stops.rs"), &stops)?;
    }
    let manifest = manifest(name, generated);
    write(&crate_dir.join("Cargo.toml"), &manifest)?;
    Ok(rust_path)
}

/// Removes the folders of the runtime libraries, which are written afresh each
/// time. A file that an earlier tsrs copied and this one does not would stay and
/// could clash with a new one (`array.rs` next to `array/mod.rs`).
fn clear_libraries(source_dir: &Path) {
    for folder in ["__rt", "__js", "__web", "__console"] {
        // Usually there is no such folder, which is fine.
        let _ = fs::remove_dir_all(source_dir.join(folder));
    }
}

fn create_dir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|error| format!("cannot create {}: {error}", path.display()))
}

pub fn write(path: &Path, content: &str) -> Result<(), String> {
    fs::write(path, content).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file that an earlier tsrs copied, and a later one no longer does, would
    /// clash with the new folders (`array.rs` next to `array/mod.rs`).
    #[test]
    fn stale_library_files_are_removed() {
        let source = std::env::temp_dir().join(format!("tsrs-stale-{}", std::process::id()));
        for folder in ["__rt", "__js", "__web", "__console"] {
            create_dir(&source.join(folder)).unwrap();
            write(&source.join(folder).join("stale.rs"), "").unwrap();
        }
        write(&source.join("keep.rs"), "").unwrap();
        clear_libraries(&source);
        for folder in ["__rt", "__js", "__web", "__console"] {
            assert!(!source.join(folder).exists(), "{folder} is still there");
        }
        assert!(source.join("keep.rs").exists());
        let _ = fs::remove_dir_all(&source);
    }
}
