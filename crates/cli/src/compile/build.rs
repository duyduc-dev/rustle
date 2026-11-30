//! The steps of one build.

use std::fs;
use std::path::{Path, PathBuf};

use super::crate_files::{write, write_crate};
use super::options::{Mode, Output};
use super::page::page;
use super::paths::build_dir;
use super::translate::translate;
use super::wasm_pack::wasm_pack;

/// Translates `file.ts` into a Rust crate in `build/file/`, then compiles it to
/// Wasm with wasm-pack. Returns the crate's folder.
pub fn build(source_path: &Path, mode: Mode, output: Output) -> Result<PathBuf, String> {
    let source = fs::read_to_string(source_path)
        .map_err(|error| format!("cannot read {}: {error}", source_path.display()))?;
    let crate_dir = build_dir(source_path)?;
    let (Some(file_name), Some(name)) = (source_path.file_name(), crate_dir.file_name()) else {
        return Err(format!("{} is not a file", source_path.display()));
    };
    let name = name.to_string_lossy().into_owned();
    let source_file = file_name.to_string_lossy();

    // Errors are reported with the path as typed, so editors can open it.
    let (program, generated) = translate(&source_path.to_string_lossy(), &source)?;
    let rust_path = write_crate(&crate_dir, &name, &source_file, &generated)?;
    if output == Output::Everything {
        println!("generated {}", rust_path.display());
    }
    if !wasm_pack(&crate_dir, &name, &source_file, &generated, mode, output)? {
        return Err(format!(
            "wasm-pack failed. If rustc rejected {}, that is a bug in tsrs: please \
             keep the source file that caused it.",
            rust_path.display()
        ));
    }
    // Written last, so the page never describes a package that failed to build.
    write(&crate_dir.join("index.html"), &page(&program, &name))?;
    Ok(crate_dir)
}
