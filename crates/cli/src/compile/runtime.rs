//! The runtime libraries, as the files copied into the crates that use them.

/// A path inside the generated crate's `src`, and the text of the file.
// `include_str!` copies a file's text into the compiled program.
pub const CORE: &[(&str, &str)] = &[
    ("__rt/hash.rs", include_str!("../../../rt-core/src/hash.rs")),
    ("__rt/walk.rs", include_str!("../../../rt-core/src/walk.rs")),
    (
        "__rt/table.rs",
        include_str!("../../../rt-core/src/table.rs"),
    ),
    ("__rt/set.rs", include_str!("../../../rt-core/src/set.rs")),
    ("__rt/map.rs", include_str!("../../../rt-core/src/map.rs")),
    ("__rt/key.rs", include_str!("../../../rt-core/src/key.rs")),
    (
        "__rt/string_at.rs",
        include_str!("../../../rt-core/src/string_at.rs"),
    ),
    (
        "__rt/array_at.rs",
        include_str!("../../../rt-core/src/array_at.rs"),
    ),
    (
        "__rt/array_splice.rs",
        include_str!("../../../rt-core/src/array_splice.rs"),
    ),
    (
        "__rt/global.rs",
        include_str!("../../../rt-core/src/global.rs"),
    ),
    (
        "__rt/number_parse.rs",
        include_str!("../../../rt-core/src/number_parse.rs"),
    ),
    (
        "__rt/number_format.rs",
        include_str!("../../../rt-core/src/number_format.rs"),
    ),
    (
        "__rt/string_literal.rs",
        include_str!("../../../rt-core/src/string_literal.rs"),
    ),
    ("__rt/same.rs", include_str!("../../../rt-core/src/same.rs")),
    (
        "__rt/array_sort.rs",
        include_str!("../../../rt-core/src/array_sort.rs"),
    ),
    (
        "__rt/array_search.rs",
        include_str!("../../../rt-core/src/array_search.rs"),
    ),
    (
        "__rt/array_join.rs",
        include_str!("../../../rt-core/src/array_join.rs"),
    ),
    (
        "__rt/array_copy.rs",
        include_str!("../../../rt-core/src/array_copy.rs"),
    ),
    (
        "__rt/string_split.rs",
        include_str!("../../../rt-core/src/string_split.rs"),
    ),
    (
        "__rt/string_search.rs",
        include_str!("../../../rt-core/src/string_search.rs"),
    ),
    (
        "__rt/string_order.rs",
        include_str!("../../../rt-core/src/string_order.rs"),
    ),
    (
        "__rt/string_edit.rs",
        include_str!("../../../rt-core/src/string_edit.rs"),
    ),
    (
        "__rt/string_case.rs",
        include_str!("../../../rt-core/src/string_case.rs"),
    ),
    (
        "__rt/array.rs",
        include_str!("../../../rt-core/src/array.rs"),
    ),
    (
        "__rt/array_iter.rs",
        include_str!("../../../rt-core/src/array_iter.rs"),
    ),
    (
        "__rt/array_methods.rs",
        include_str!("../../../rt-core/src/array_methods.rs"),
    ),
    (
        "__rt/captured.rs",
        include_str!("../../../rt-core/src/captured.rs"),
    ),
    (
        "__rt/chained.rs",
        include_str!("../../../rt-core/src/chained.rs"),
    ),
    (
        "__rt/field.rs",
        include_str!("../../../rt-core/src/field.rs"),
    ),
    (
        "__rt/index.rs",
        include_str!("../../../rt-core/src/index.rs"),
    ),
    ("__rt/mod.rs", include_str!("../../../rt-core/src/lib.rs")),
    (
        "__rt/release.rs",
        include_str!("../../../rt-core/src/release.rs"),
    ),
    (
        "__rt/string.rs",
        include_str!("../../../rt-core/src/string.rs"),
    ),
    (
        "__rt/string_methods.rs",
        include_str!("../../../rt-core/src/string_methods.rs"),
    ),
    (
        "__rt/string_traits.rs",
        include_str!("../../../rt-core/src/string_traits.rs"),
    ),
];

pub const WEB: &[(&str, &str)] = &[
    (
        "__web/timers.rs",
        include_str!("../../../rt-web/src/web/timers.rs"),
    ),
    (
        "__web/style.rs",
        include_str!("../../../rt-web/src/web/style.rs"),
    ),
    (
        "__web/query.rs",
        include_str!("../../../rt-web/src/web/query.rs"),
    ),
    (
        "__web/classes.rs",
        include_str!("../../../rt-web/src/web/classes.rs"),
    ),
    (
        "__web/attributes.rs",
        include_str!("../../../rt-web/src/web/attributes.rs"),
    ),
    (
        "__web/calls.rs",
        include_str!("../../../rt-web/src/web/calls.rs"),
    ),
    (
        "__web/document.rs",
        include_str!("../../../rt-web/src/web/document.rs"),
    ),
    (
        "__web/element.rs",
        include_str!("../../../rt-web/src/web/element.rs"),
    ),
    (
        "__web/events.rs",
        include_str!("../../../rt-web/src/web/events.rs"),
    ),
    (
        "__web/inputs.rs",
        include_str!("../../../rt-web/src/web/inputs.rs"),
    ),
    (
        "__web/mod.rs",
        include_str!("../../../rt-web/src/web/mod.rs"),
    ),
    (
        "__web/pending.rs",
        include_str!("../../../rt-web/src/web/pending.rs"),
    ),
    (
        "__web/shim.rs",
        include_str!("../../../rt-web/src/web/shim.rs"),
    ),
    (
        "__web/strings.rs",
        include_str!("../../../rt-web/src/web/strings.rs"),
    ),
    (
        "__web/text.rs",
        include_str!("../../../rt-web/src/web/text.rs"),
    ),
    (
        "__web/tree.rs",
        include_str!("../../../rt-web/src/web/tree.rs"),
    ),
];

pub const CONSOLE: &[(&str, &str)] = &[
    (
        "__console/collections.rs",
        include_str!("../../../rt-console/src/console/collections.rs"),
    ),
    (
        "__console/method.rs",
        include_str!("../../../rt-console/src/console/method.rs"),
    ),
    (
        "__console/copier.rs",
        include_str!("../../../rt-console/src/console/copier.rs"),
    ),
    (
        "__console/call.rs",
        include_str!("../../../rt-console/src/console/call.rs"),
    ),
    (
        "__console/mod.rs",
        include_str!("../../../rt-console/src/console/mod.rs"),
    ),
    (
        "__console/objects.rs",
        include_str!("../../../rt-console/src/console/objects.rs"),
    ),
    (
        "__console/shim.rs",
        include_str!("../../../rt-console/src/console/shim.rs"),
    ),
    (
        "__console/values.rs",
        include_str!("../../../rt-console/src/console/values.rs"),
    ),
];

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
            ("rt-web/src/web", WEB),
            ("rt-console/src/console", CONSOLE),
        ] {
            let mut found = 0;
            for entry in std::fs::read_dir(crates.join(folder)).unwrap() {
                let path = entry.unwrap().path();
                // Folders hold the libraries' own tests, which are not copied.
                if path.is_dir() {
                    assert!(path.ends_with("tests"), "{} is not copied", path.display());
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
            assert_eq!(found, files.len(), "{folder}");
        }
    }
}
