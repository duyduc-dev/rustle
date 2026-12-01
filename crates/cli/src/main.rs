//! The `tsrs` command line tool.

mod args;
mod compile;
mod rustc;
mod serve;
mod watch;

use std::env;
use std::process::ExitCode;

use args::{Task, USAGE, task};
use compile::{Mode, Output};

fn main() -> ExitCode {
    // The first argument is the program's own path, so skip it.
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(task) = task(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let done = match task {
        Task::Build { file, quick } => {
            let mode = if quick { Mode::Quick } else { Mode::Release };
            let mut sources = compile::Sources::default();
            compile::build(&file, mode, Output::Everything, &mut sources).map(|crate_dir| {
                println!();
                println!("built {}", crate_dir.join("pkg").display());
                println!("run it:");
                println!(
                    "  python3 -m http.server 8080 --bind 127.0.0.1 --directory {}",
                    crate_dir.display()
                );
                println!("  open http://127.0.0.1:8080");
                println!("or, rebuilding after each change:");
                println!("  tsrs serve {}", file.display());
            })
        }
        Task::Watch { file, release } => watch::watch(&file, watch_mode(release), || {}),
        Task::Serve {
            file,
            release,
            port,
        } => serve::serve(&file, watch_mode(release), port),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn watch_mode(release: bool) -> Mode {
    if release { Mode::Release } else { Mode::Quick }
}
