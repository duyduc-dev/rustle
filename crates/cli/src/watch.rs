//! `tsrs watch`: builds again whenever one of the source files changes.

use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crate::compile::{self, Mode, Output, Sources};

/// How often the files are looked at.
const PAUSE: Duration = Duration::from_millis(200);

/// Builds now and after every change, until the program is ended with Ctrl-C.
/// `built` runs after each build that succeeds.
// `impl Fn()` accepts any function or closure that takes nothing.
pub fn watch(source: &Path, mode: Mode, built: impl Fn()) -> Result<(), String> {
    // Fail at once for a name that is wrong from the start.
    fs::read_to_string(source)
        .map_err(|error| format!("cannot read {}: {error}", source.display()))?;
    if mode == Mode::Quick {
        println!("quick builds: the code runs slower than with --release");
    }
    println!("the first build compiles libraries and takes longer");
    loop {
        println!("\nbuilding {}...", source.display());
        let started = Instant::now();
        let mut sources = Sources::default();
        match compile::build(source, mode, Output::Problems, &mut sources) {
            Ok(_) => {
                println!("built in {:.1} s", started.elapsed().as_secs_f64());
                built();
            }
            Err(message) => eprintln!("{message}"),
        }
        println!("watching {} (Ctrl-C to stop)", source.display());
        wait_for_change(source, &sources);
    }
}

/// Waits until one of the files holds something other than what was built.
///
/// The text is compared rather than the file's time, so saving without a change
/// builds nothing. Many editors save by replacing the file, so it may be missing
/// or half written for a moment.
fn wait_for_change(entry: &Path, built: &Sources) {
    loop {
        thread::sleep(PAUSE);
        let now = built.now();
        if built.unchanged(&now) || !entry.is_file() {
            continue;
        }
        // Wait until two looks in a row agree, so that writing has finished.
        thread::sleep(PAUSE / 2);
        if built.now() == now {
            return;
        }
    }
}
