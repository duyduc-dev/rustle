//! `tsrs serve`: watches, serves the build folder to the browser, and loads the
//! page again after each build. A small server for work on one machine, written
//! with the standard library only.

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::compile::{self, Mode};
use crate::watch;

/// Where a page asks which build is current.
const VERSION_PATH: &str = "/__tsrs/version";

/// Added to every page served. `__VERSION__` is the build the page came from.
const RELOAD: &str = r#"<script type="module">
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
const NOT_BUILT: &str = "<!doctype html><meta charset=\"utf-8\"><title>tsrs</title>\
<p>Nothing is built yet. The terminal says why. This page loads when it is.</p>\n";

pub fn serve(source: &Path, mode: Mode, port: u16) -> Result<(), String> {
    let root = compile::build_dir(source)?;
    // Only this machine can connect to 127.0.0.1.
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|error| {
        format!("cannot use port {port}: {error}\nchoose another with --port <number>")
    })?;
    // With `--port 0` the system picks a free one.
    let port = listener
        .local_addr()
        .map_err(|error| format!("cannot read the server's address: {error}"))?
        .port();
    // Starting from the time means that pages left open by an earlier run also
    // see a change.
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_millis() as u64);
    // `Arc` is `Rc` for values that several threads share. An `AtomicU64` is a
    // number that one thread can change while another reads it.
    let version = Arc::new(AtomicU64::new(started));

    let server_version = Arc::clone(&version);
    // A thread runs at the same time as the rest, like a worker in JS.
    thread::spawn(move || {
        // A connection that failed to open is skipped.
        for stream in listener.incoming().flatten() {
            let root = root.clone();
            let version = Arc::clone(&server_version);
            // One thread each, so a slow request holds up no other.
            thread::spawn(move || {
                // The browser may close a connection at any time: ignore that.
                let _ = answer(stream, &root, port, version.load(Ordering::SeqCst));
            });
        }
    });

    println!("serving http://127.0.0.1:{port}");
    watch::watch(source, mode, || {
        version.fetch_add(1, Ordering::SeqCst);
    })
}

/// What is sent back for a request.
struct Response {
    status: &'static str,
    content_type: &'static str,
    body: Vec<u8>,
}

fn answer(mut stream: TcpStream, root: &Path, port: u16, version: u64) -> std::io::Result<()> {
    // Browsers open spare connections and send nothing on them.
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut request = Vec::new();
    let mut buffer = [0; 1024];
    // The headers end with an empty line. Nothing after them is needed.
    while !request.windows(4).any(|part| part == b"\r\n\r\n") {
        let read = stream.read(&mut buffer)?;
        if read == 0 || request.len() > 16 * 1024 {
            return Ok(());
        }
        request.extend_from_slice(&buffer[..read]);
    }
    let request = String::from_utf8_lossy(&request);
    let mut words = request.split_whitespace();
    let (method, target) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    let response = if !is_local(&request, port) {
        text("403 Forbidden", "this server only answers as localhost")
    } else if method != "GET" && method != "HEAD" {
        text("405 Method Not Allowed", "only GET and HEAD")
    } else {
        // What follows `?` does not choose the file.
        let path = target.split('?').next().unwrap_or("");
        respond(root, path, version)
    };
    write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n",
        response.status,
        response.content_type,
        response.body.len()
    )?;
    if method != "HEAD" {
        stream.write_all(&response.body)?;
    }
    Ok(())
}

/// Was the server addressed by a name of this machine? A web page elsewhere
/// could point its own host name at 127.0.0.1 and read the files through it.
fn is_local(request: &str, port: u16) -> bool {
    request
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("host"))
        .is_some_and(|(_, host)| {
            let host = host.trim();
            host == format!("127.0.0.1:{port}") || host == format!("localhost:{port}")
        })
}

fn text(status: &'static str, message: &str) -> Response {
    Response {
        status,
        content_type: "text/plain; charset=utf-8",
        body: message.as_bytes().to_vec(),
    }
}

fn respond(root: &Path, path: &str, version: u64) -> Response {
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

/// The file a request path names, inside `root`. Names starting with `.` are
/// refused, which also rules out `..`, as is anything else unusual.
fn file_for(root: &Path, path: &str) -> Option<PathBuf> {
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

fn content_type(file: &Path) -> &'static str {
    match file.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        // Needed for the browser to compile the Wasm while it downloads.
        Some("wasm") => "application/wasm",
        Some("json") => "application/json",
        _ => "text/plain; charset=utf-8",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_inside_the_folder() {
        let root = Path::new("/site");
        let found = |path| file_for(root, path);
        assert_eq!(found("/"), Some(root.join("index.html")));
        assert_eq!(
            found("/pkg/app_bg.wasm"),
            Some(root.join("pkg/app_bg.wasm"))
        );
        for path in [
            "",
            "index.html",
            "//etc/passwd",
            "/../secret",
            "/pkg/../../secret",
            "/pkg/..",
            "/.hidden",
            "/%2e%2e/secret",
            "/a\\..\\b",
            "/pkg/",
        ] {
            assert_eq!(found(path), None, "{path}");
        }
    }

    #[test]
    fn only_requests_for_this_machine() {
        let request = |host: &str| format!("GET / HTTP/1.1\r\nHost: {host}\r\n\r\n");
        assert!(is_local(&request("127.0.0.1:80"), 80));
        assert!(is_local(&request("localhost:80"), 80));
        assert!(!is_local(&request("example.com:80"), 80));
        assert!(!is_local(&request("127.0.0.1:81"), 80));
        assert!(!is_local("GET / HTTP/1.1\r\n\r\n", 80));
    }

    #[test]
    fn pages_learn_the_build_they_came_from() {
        let root = Path::new("/nowhere");
        let waiting = respond(root, "/", 7);
        assert_eq!(waiting.status, "404 Not Found");
        assert!(
            String::from_utf8(waiting.body)
                .unwrap()
                .contains("!== \"7\"")
        );
        assert_eq!(respond(root, VERSION_PATH, 7).body, b"7");
    }
}
