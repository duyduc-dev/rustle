//! `tsrs serve`: watches, serves the build folder to the browser, and loads the
//! page again after each build. A small server for work on one machine, written
//! with the standard library only.

mod files;
mod request;
mod respond;
#[cfg(test)]
mod tests;

use std::net::TcpListener;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::compile::{self, Mode};
use crate::watch;
use request::answer;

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
