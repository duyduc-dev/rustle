//! The steps of one build.

use std::path::{Path, PathBuf};

use super::crate_files::{write, write_crate};
use super::options::{Mode, Output};
use super::page::page;
use super::paths::build_dir;
use super::sources::Sources;
use super::translate::translate;
use super::values::patch_package;
use super::wasm_pack::wasm_pack;

/// Translates `file.ts`, with what it imports, into a Rust crate in
/// `build/file/`, then compiles it to Wasm with wasm-pack. Returns the crate's
/// folder. `sources` remembers the files read.
pub fn build(
    source_path: &Path,
    mode: Mode,
    output: Output,
    sources: &mut Sources,
) -> Result<PathBuf, String> {
    let entry = source_path.to_string_lossy();
    // Read first, to say plainly when the file itself cannot be read.
    sources
        .read(&entry)
        .map_err(|error| format!("cannot read {entry}: {error}"))?;
    let crate_dir = build_dir(source_path)?;
    let Some(name) = crate_dir.file_name() else {
        return Err(format!("{entry} is not a file"));
    };
    let name = name.to_string_lossy().into_owned();

    // Errors are reported with the path as typed, so editors can open it.
    let (program, generated) = translate(&entry, sources)?;
    let rust_path = write_crate(&crate_dir, &name, &generated)?;
    if output == Output::Everything {
        println!("generated {}", rust_path.display());
    }
    if !wasm_pack(&crate_dir, &name, &generated, mode, output)? {
        return Err(format!(
            "wasm-pack failed. If rustc rejected {}, that is a bug in tsrs: please \
             keep the source files that caused it.",
            rust_path.display()
        ));
    }
    patch_package(&crate_dir.join("pkg"), &name)?;
    // Written last, so the page never describes a package that failed to build.
    write(&crate_dir.join("index.html"), &page(&program, &name))?;
    Ok(crate_dir)
}
