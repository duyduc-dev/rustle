//! Where the file that an `import` names is.

use std::path::{Component, Path, PathBuf};

/// The path that `specifier`, written in the file `importer`, points at. `.ts`
/// is added unless it is there. The error says why tsrs cannot follow it.
pub(crate) fn target(importer: &str, specifier: &str) -> Result<String, String> {
    if !(specifier.starts_with("./") || specifier.starts_with("../")) {
        return Err(format!(
            "cannot import \"{}\": only files of your own project can be imported",
            specifier.escape_debug()
        ));
    }
    // The name ends up in comments of the generated code, which a line break
    // would end.
    if specifier.chars().any(char::is_control) {
        return Err("an import path cannot hold control characters".to_string());
    }
    let ending = if specifier.ends_with(".ts") {
        ""
    } else {
        ".ts"
    };
    let folder = Path::new(importer).parent().unwrap_or(Path::new(""));
    let joined = folder.join(format!("{specifier}{ending}"));
    Ok(tidy(&joined).to_string_lossy().into_owned())
}

/// The path with its `.` and `..` worked out, going by the text alone.
fn tidy(path: &Path) -> PathBuf {
    let mut parts: Vec<Component> = Vec::new();
    for part in path.components() {
        match (part, parts.last()) {
            (Component::CurDir, _) => {}
            // `a/b/..` is `a`.
            (Component::ParentDir, Some(Component::Normal(_))) => {
                parts.pop();
            }
            // Nothing is above the root.
            (Component::ParentDir, Some(Component::RootDir)) => {}
            _ => parts.push(part),
        }
    }
    parts.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_relative_paths() {
        let at = |importer, specifier| target(importer, specifier).unwrap();
        assert_eq!(at("main.ts", "./math"), "math.ts");
        assert_eq!(at("main.ts", "./math.ts"), "math.ts");
        assert_eq!(at("app/main.ts", "./lib/math"), "app/lib/math.ts");
        assert_eq!(at("app/lib/math.ts", "../main"), "app/main.ts");
        assert_eq!(at("main.ts", "../shared/a"), "../shared/a.ts");
        assert_eq!(at("main.ts", "../../a"), "../../a.ts");
        assert_eq!(at("../x/main.ts", "../../a"), "../../a.ts");
        assert_eq!(at("/p/app/main.ts", "../a"), "/p/a.ts");
        assert_eq!(at("/main.ts", "../../a"), "/a.ts");
    }
}
