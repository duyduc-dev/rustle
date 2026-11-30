//! The `tsrs` command line tool.

mod compile;
mod rustc;
mod serve;
mod watch;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use compile::{Mode, Output};

const USAGE: &str = "usage:
  tsrs build <file.ts> [--quick]                       compile to Wasm, in build/<file>/
  tsrs watch <file.ts> [--release]                     build again after each change
  tsrs serve <file.ts> [--release] [--port <number>]   also serve the page and reload it

`watch` and `serve` make quick builds, which run slower, unless given --release.";

const DEFAULT_PORT: u16 = 8080;

/// What the arguments ask for.
#[derive(Debug, PartialEq)]
enum Task {
    Build {
        file: PathBuf,
        quick: bool,
    },
    Watch {
        file: PathBuf,
        release: bool,
    },
    Serve {
        file: PathBuf,
        release: bool,
        port: u16,
    },
}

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
            compile::build(&file, mode, Output::Everything).map(|crate_dir| {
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

/// `None` if the arguments make no sense.
fn task(args: &[String]) -> Option<Task> {
    let (command, rest) = args.split_first()?;
    let mut file = None;
    let mut quick = false;
    let mut release = false;
    let mut port = None;
    let mut rest = rest.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--quick" if command == "build" => quick = true,
            "--release" if command != "build" => release = true,
            "--port" if command == "serve" => port = Some(rest.next()?.parse().ok()?),
            other if other.starts_with('-') || file.is_some() => return None,
            other => file = Some(PathBuf::from(other)),
        }
    }
    let file = file?;
    match command.as_str() {
        "build" => Some(Task::Build { file, quick }),
        "watch" => Some(Task::Watch { file, release }),
        "serve" => Some(Task::Serve {
            file,
            release,
            port: port.unwrap_or(DEFAULT_PORT),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(line: &str) -> Option<Task> {
        let args: Vec<String> = line.split_whitespace().map(str::to_string).collect();
        task(&args)
    }

    #[test]
    fn reads_the_arguments() {
        let file = PathBuf::from("a.ts");
        let built = |quick| {
            Some(Task::Build {
                file: file.clone(),
                quick,
            })
        };
        assert_eq!(parsed("build a.ts"), built(false));
        assert_eq!(parsed("build --quick a.ts"), built(true));
        assert_eq!(
            parsed("watch a.ts --release"),
            Some(Task::Watch {
                file: file.clone(),
                release: true
            })
        );
        assert_eq!(
            parsed("serve a.ts --port 0"),
            Some(Task::Serve {
                file,
                release: false,
                port: 0
            })
        );
        for wrong in [
            "",
            "build",
            "run a.ts",
            "build a.ts b.ts",
            "build a.ts --release",
            "watch a.ts --quick",
            "watch a.ts --port 1",
            "serve a.ts --port",
            "serve a.ts --port 70000",
            "build --help",
        ] {
            assert_eq!(parsed(wrong), None, "{wrong}");
        }
    }
}
