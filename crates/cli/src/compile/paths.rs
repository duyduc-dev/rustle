//! Where a build goes, and what it is called.

use std::path::{Path, PathBuf};

/// Where all generated crates in `build/` keep what Cargo compiles, so that the
/// libraries are compiled once and not once for every source file. A source file
/// cannot produce a folder with this name: `.` is not kept in names.
pub const TARGET_DIR: &str = "build/.cargo-target";

/// The folder a source file is built into: `build/<name>`.
pub fn build_dir(source_path: &Path) -> Result<PathBuf, String> {
    let Some(stem) = source_path.file_stem() else {
        return Err(format!("{} is not a file", source_path.display()));
    };
    let name = output_name(&stem.to_string_lossy());
    if name.starts_with("__") {
        return Err("a source file name cannot start with `__`".to_string());
    }
    Ok(PathBuf::from("build").join(name))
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

/// The package name of a generated crate. Crates share a target folder, so each
/// needs its own. Cargo reads `-` as `_` in file names, so both are spelled out.
pub fn package_name(name: &str) -> String {
    format!("tsrs_app_{}", name.replace('_', "_u").replace('-', "_d"))
}
