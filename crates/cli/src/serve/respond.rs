//! What is sent back for a path.

use std::fs;
use std::path::Path;

use super::files::{content_type, file_for};

/// Where a page asks which build is current.
pub(super) const VERSION_PATH: &str = "/__tsrs/version";

/// Added to every page served. `__VERSION__` is the build the page came from.
pub(super) const RELOAD: &str = r#"<script type="module">
  // Added by `tsrs serve`: loads the page again after each new build.
  setInterval(async () => {
    try {
      const response = await fetch("/__tsrs/version", { cache: "no-store" });
      if ((await response.text()) !== "__VERSION__") location.reload();
    } catch {
      // The server is not running. Try again later.
    }
  }, 500);
</script>
"#;

/// Shown before the first build has succeeded.
pub(super) const NOT_BUILT: &str = "<!doctype html><meta charset=\"utf-8\"><title>tsrs</title>\
<p>Nothing is built yet. The terminal says why. This page loads when it is.</p>\n";

/// What is sent back for a request.
pub(super) struct Response {
    pub(super) status: &'static str,
    pub(super) content_type: &'static str,
    pub(super) body: Vec<u8>,
}

pub(super) fn text(status: &'static str, message: &str) -> Response {
    Response {
        status,
        content_type: "text/plain; charset=utf-8",
        body: message.as_bytes().to_vec(),
    }
}

pub(super) fn respond(root: &Path, path: &str, version: u64) -> Response {
    if path == VERSION_PATH {
        return text("200 OK", &version.to_string());
    }
    let Some(file) = file_for(root, path) else {
        return text("404 Not Found", "not found");
    };
    let content_type = content_type(&file);
    let is_page = content_type.starts_with("text/html");
    let reload = RELOAD.replace("__VERSION__", &version.to_string());
    match fs::read(&file) {
        Ok(mut body) => {
            if is_page {
                body.extend_from_slice(reload.as_bytes());
            }
            Response {
                status: "200 OK",
                content_type,
                body,
            }
        }
        Err(_) if path == "/" => Response {
            status: "404 Not Found",
            content_type: "text/html; charset=utf-8",
            body: format!("{NOT_BUILT}{reload}").into_bytes(),
        },
        Err(_) => text("404 Not Found", "not found"),
    }
}
