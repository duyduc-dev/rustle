//! Reading one request and sending the answer.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;

use super::respond::{respond, text};

pub(super) fn answer(
    mut stream: TcpStream,
    root: &Path,
    port: u16,
    version: u64,
) -> std::io::Result<()> {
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
pub(super) fn is_local(request: &str, port: u16) -> bool {
    request
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("host"))
        .is_some_and(|(_, host)| {
            let host = host.trim();
            host == format!("127.0.0.1:{port}") || host == format!("localhost:{port}")
        })
}
