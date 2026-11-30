//! Which file a request names.

use std::path::{Path, PathBuf};

/// The file a request path names, inside `root`. Names starting with `.` are
/// refused, which also rules out `..`, as is anything else unusual.
pub(super) fn file_for(root: &Path, path: &str) -> Option<PathBuf> {
    let path = path.strip_prefix('/')?;
    if path.is_empty() {
        return Some(root.join("index.html"));
    }
    let mut file = root.to_path_buf();
    for part in path.split('/') {
        let plain = part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
        if part.is_empty() || part.starts_with('.') || !plain {
            return None;
        }
        file.push(part);
    }
    Some(file)
}

pub(super) fn content_type(file: &Path) -> &'static str {
    match file.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        // Needed for the browser to compile the Wasm while it downloads.
        Some("wasm") => "application/wasm",
        Some("json") => "application/json",
        _ => "text/plain; charset=utf-8",
    }
}
