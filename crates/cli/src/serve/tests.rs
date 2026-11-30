//! Tests of the server's rules.

use std::path::Path;

use super::files::file_for;
use super::request::is_local;
use super::respond::{VERSION_PATH, respond};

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
