//! Reading the command line.

use std::path::PathBuf;

pub const USAGE: &str = "usage:
  tsrs build <file.ts> [--quick]                       compile to Wasm, in build/<file>/
  tsrs build <file.ts> --watch [--release]             build again after each change
  tsrs watch <file.ts> [--release]                     the same as build --watch
  tsrs serve <file.ts> [--release] [--port <number>]   also serve the page and reload it

`--watch`, `watch` and `serve` make quick builds, which run slower, unless given --release.";

pub const DEFAULT_PORT: u16 = 8080;

/// What the arguments ask for.
#[derive(Debug, PartialEq)]
pub enum Task {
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

/// `None` if the arguments make no sense.
pub fn task(args: &[String]) -> Option<Task> {
    let (command, rest) = args.split_first()?;
    let mut file = None;
    let mut quick = false;
    let mut release = false;
    let mut watching = false;
    let mut port = None;
    let mut rest = rest.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--quick" if command == "build" => quick = true,
            "--watch" if command == "build" => watching = true,
            "--release" => release = true,
            "--port" if command == "serve" => port = Some(rest.next()?.parse().ok()?),
            other if other.starts_with('-') || file.is_some() => return None,
            other => file = Some(PathBuf::from(other)),
        }
    }
    let file = file?;
    // `--release` is for a build that is rebuilt (`--watch`), and it cannot go with `--quick`.
    if command == "build" && release && (!watching || quick) {
        return None;
    }
    match command.as_str() {
        "build" if watching => Some(Task::Watch { file, release }),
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
        // `build --watch` is `watch`: quick builds, unless `--release`.
        let watched = |release| {
            Some(Task::Watch {
                file: file.clone(),
                release,
            })
        };
        assert_eq!(parsed("build a.ts --watch"), watched(false));
        assert_eq!(parsed("build --watch a.ts"), watched(false));
        assert_eq!(parsed("build a.ts --watch --quick"), watched(false));
        assert_eq!(parsed("build a.ts --watch --release"), watched(true));
        assert_eq!(parsed("build a.ts --release --watch"), watched(true));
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
            "build a.ts --watch --quick --release",
            "watch a.ts --watch",
            "serve a.ts --watch",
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
