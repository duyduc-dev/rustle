//! `tsrs watch`: builds again whenever the source file changes.

use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crate::compile::{self, Mode, Output};

/// How often the file is looked at.
const PAUSE: Duration = Duration::from_millis(200);

/// Builds now and after every change, until the program is ended with Ctrl-C.
/// `built` runs after each build that succeeds.
// `impl Fn()` accepts any function or closure that takes nothing.
pub fn watch(source: &Path, mode: Mode, built: impl Fn()) -> Result<(), String> {
    // Fail at once for a name that is wrong from the start.
    let mut text = read(source)?;
    if mode == Mode::Quick {
        println!("quick builds: the code runs slower than with --release");
    }
    println!("the first build compiles libraries and takes longer");
    loop {
        println!("\nbuilding {}...", source.display());
        let started = Instant::now();
        match compile::build(source, mode, Output::Problems) {
            Ok(_) => {
                println!("built in {:.1} s", started.elapsed().as_secs_f64());
                built();
            }
            Err(message) => eprintln!("{message}"),
        }
        println!("watching {} (Ctrl-C to stop)", source.display());
        text = next_version(source, &text);
    }
}

fn read(source: &Path) -> Result<String, String> {
    fs::read_to_string(source).map_err(|error| format!("cannot read {}: {error}", source.display()))
}

/// Waits until the file holds something other than `old`.
///
/// The text is compared rather than the file's time, so saving without a change
/// builds nothing. Many editors save by replacing the file, so it may be missing
/// or half written for a moment.
fn next_version(source: &Path, old: &str) -> String {
    loop {
        thread::sleep(PAUSE);
        let Ok(text) = read(source) else {
            continue;
        };
        if text == old {
            continue;
        }
        // Wait until two looks in a row agree, so that writing has finished.
        thread::sleep(PAUSE / 2);
        if read(source).is_ok_and(|again| again == text) {
            return text;
        }
    }
}
