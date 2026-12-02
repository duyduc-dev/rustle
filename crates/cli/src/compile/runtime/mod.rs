//! The runtime libraries, as the files copied into the crates that use them. Each
//! list pairs a path inside the generated crate's `src` with the text of a file,
//! which `include_str!` copies into the compiled program.

mod console_files;
mod core_files;
mod js_files;
mod web_files;

pub use console_files::CONSOLE;
pub use core_files::CORE;
pub use js_files::JS;
pub use web_files::WEB;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// A file missing from a list would break the generated crates.
    #[test]
    fn every_file_of_the_libraries_is_copied() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for (folder, files) in [
            ("rt-core/src", CORE),
            ("rt-js/src/js", JS),
            ("rt-web/src/web", WEB),
            ("rt-console/src/console", CONSOLE),
        ] {
            let mut found = 0;
            let mut folders = vec![crates.join(folder)];
            while let Some(folder) = folders.pop() {
                for entry in std::fs::read_dir(folder).unwrap() {
                    let path = entry.unwrap().path();
                    // Folders called `tests` hold the libraries' own tests, which
                    // are not copied. Other folders are searched.
                    if path.is_dir() {
                        if !path.ends_with("tests") {
                            folders.push(path);
                        }
                        continue;
                    }
                    let text = std::fs::read_to_string(&path).unwrap();
                    assert!(
                        files.iter().any(|(_, copied)| *copied == text),
                        "add {} to the list",
                        path.display()
                    );
                    found += 1;
                }
            }
            assert_eq!(found, files.len(), "{folder}");
        }
    }
}
