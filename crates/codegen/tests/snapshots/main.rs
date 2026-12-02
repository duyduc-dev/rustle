//! Compares generated Rust with the expected files in `tests/snapshots/`.
//!
//! After an intended change, rewrite them and review the diff:
//! `UPDATE_SNAPSHOTS=1 cargo test`

mod early;
mod later;
mod middle;
mod recent;

use std::env;
use std::fs;
use std::path::Path;

/// The Rust for `source`, which is relative to the repository root.
pub(crate) fn generated(source: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source_path = root.join(source);
    let read = |path: &str| {
        let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
        // An import may lead back to a file by a path written another way.
        let real = fs::canonicalize(path).map_err(|error| error.to_string())?;
        Ok(tsrs_frontend::Found {
            id: real.to_string_lossy().into_owned(),
            text,
        })
    };
    let entry = source_path.to_str().unwrap();
    let parsed = tsrs_frontend::parse_files(entry, read)
        .unwrap_or_else(|failure| panic!("{}", failure.render()))
        .program;
    let program = tsrs_checker::check(&parsed).unwrap_or_else(|errors| panic!("{errors:?}"));
    tsrs_codegen::generate(&program).rust
}

/// `source` is relative to the repository root.
pub(crate) fn check(source: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file_name = Path::new(source).file_name().unwrap().to_str().unwrap();
    let actual = generated(source);
    let snapshot_path = root
        .join("tests/snapshots")
        .join(file_name)
        .with_extension("rs");
    if env::var_os("UPDATE_SNAPSHOTS").is_some() {
        fs::write(&snapshot_path, &actual).unwrap();
        return;
    }
    let expected = fs::read_to_string(&snapshot_path).unwrap_or_default();
    assert_eq!(
        actual,
        expected,
        "generated Rust differs from {}\nrun `UPDATE_SNAPSHOTS=1 cargo test` to accept",
        snapshot_path.display()
    );
}
