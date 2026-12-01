//! Reading the files of a program, and putting them in the order they run in.

use std::collections::HashMap;

use oxc_allocator::Allocator;

use crate::diagnostic::LineIndex;
use crate::modules::{Failure, Found, Request, requests, target};
use crate::parse::parse_script;

/// A file of the program.
pub(crate) struct Module {
    /// As errors name it.
    pub(crate) path: String,
    /// From the folder of the file being built.
    pub(crate) name: String,
    pub(crate) text: String,
    /// Whether the program runs this file: it is the one being built, or is
    /// imported by a file that runs, other than for types.
    pub(crate) runs: bool,
    /// The file each `import` declaration names, in the order written.
    pub(crate) targets: Vec<usize>,
}

/// The files, those that run first and in the order they run, and which of them
/// is being built.
pub(crate) struct Loaded {
    pub(crate) modules: Vec<Module>,
    pub(crate) entry: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Found,
    /// Its imports are being followed.
    Open,
    Done,
}

struct Loader<R> {
    read: R,
    modules: Vec<Module>,
    requests: Vec<Vec<Request>>,
    states: Vec<State>,
    by_id: HashMap<String, usize>,
    /// The open files, outermost first.
    open: Vec<usize>,
    order: Vec<usize>,
}

/// Reads `entry` and every file it imports. `read` is given a path and says what
/// is there, or why it cannot be read.
pub(crate) fn load(
    entry: &str,
    read: impl FnMut(&str) -> Result<Found, String>,
) -> Result<Loaded, Failure> {
    let mut loader = Loader {
        read,
        modules: Vec::new(),
        requests: Vec::new(),
        states: Vec::new(),
        by_id: HashMap::new(),
        open: Vec::new(),
        order: Vec::new(),
    };
    let name = std::path::Path::new(entry)
        .file_name()
        .map_or(entry.to_string(), |name| {
            name.to_string_lossy().into_owned()
        });
    let found = (loader.read)(entry).map_err(|reason| {
        // No line to point at.
        let message = format!("cannot read the file: {reason}");
        let error = LineIndex::new(entry, "", 0).diagnostic(0, message);
        Failure {
            error,
            source: String::new(),
        }
    })?;
    loader.add(entry.to_string(), name, found)?;
    // First what runs, so that its order is the order it runs in.
    loader.visit(0, true)?;
    // Then what is only imported for types, which may add more files.
    let mut next = 0;
    while next < loader.modules.len() {
        if loader.states[next] == State::Found {
            loader.visit(next, false)?;
        }
        next += 1;
    }
    Ok(loader.finish())
}

impl<R: FnMut(&str) -> Result<Found, String>> Loader<R> {
    /// Takes in a file that has been read, unless it is already there.
    fn add(&mut self, path: String, name: String, found: Found) -> Result<usize, Failure> {
        if let Some(&known) = self.by_id.get(&found.id) {
            return Ok(known);
        }
        let allocator = Allocator::default();
        let wanted = match parse_script(&allocator, &path, &found.text, 0) {
            Ok((_, program)) => requests(&program),
            Err(error) => {
                return Err(Failure {
                    error,
                    source: found.text,
                });
            }
        };
        let at = self.modules.len();
        self.by_id.insert(found.id, at);
        self.requests.push(wanted);
        self.states.push(State::Found);
        self.modules.push(Module {
            path,
            name,
            text: found.text,
            runs: false,
            targets: Vec::new(),
        });
        Ok(at)
    }

    /// Follows the imports of a file, depth first, and gives it its place in the
    /// order: after everything it needs.
    fn visit(&mut self, at: usize, runs: bool) -> Result<(), Failure> {
        self.states[at] = State::Open;
        self.open.push(at);
        for number in 0..self.requests[at].len() {
            let target = self.follow(at, number)?;
            self.modules[at].targets.push(target);
            if self.requests[at][number].type_only {
                continue;
            }
            match self.states[target] {
                State::Found => self.visit(target, runs)?,
                // Nothing runs, so a circle does no harm.
                State::Open if runs => return Err(self.circle(at, number, target)),
                State::Open | State::Done => {}
            }
        }
        self.open.pop();
        self.states[at] = State::Done;
        self.modules[at].runs = runs;
        self.order.push(at);
        Ok(())
    }

    /// The file that one import names, reading it if it is new.
    fn follow(&mut self, at: usize, number: usize) -> Result<usize, Failure> {
        let request = &self.requests[at][number];
        let (specifier, offset) = (request.specifier.clone(), request.offset);
        let module = &self.modules[at];
        let path = target(&module.path, &specifier);
        let path = path.map_err(|message| self.error(at, offset, message, None))?;
        let name = target(&module.name, &specifier).expect("the same text was just accepted");
        let found = (self.read)(&path).map_err(|reason| {
            let message = format!("cannot read `{path}`: {reason}");
            self.error(at, offset, message, None)
        })?;
        self.add(path, name, found)
    }

    fn circle(&self, at: usize, number: usize, target: usize) -> Failure {
        let from = self.open.iter().position(|&open| open == target);
        let mut names: Vec<&str> = self.open[from.unwrap_or(0)..]
            .iter()
            .map(|&open| self.modules[open].name.as_str())
            .collect();
        names.push(&self.modules[target].name);
        let message = format!("circular import: {}", names.join(" -> "));
        let help = "move what both files need into a third one, or write `import type` if only \
                    types are needed";
        self.error(at, self.requests[at][number].offset, message, Some(help))
    }

    fn error(&self, at: usize, offset: u32, message: String, help: Option<&str>) -> Failure {
        let module = &self.modules[at];
        let positions = LineIndex::new(&module.path, &module.text, 0);
        let mut error = positions.diagnostic(offset as usize, message);
        if let Some(help) = help {
            error = error.with_help(help);
        }
        Failure {
            error,
            source: module.text.clone(),
        }
    }

    /// The files in their order, with `targets` counting in that order.
    fn finish(self) -> Loaded {
        let mut places = vec![0; self.modules.len()];
        for (place, &at) in self.order.iter().enumerate() {
            places[at] = place;
        }
        // `Option` lets each module be moved out of the list once.
        let mut found: Vec<Option<Module>> = self.modules.into_iter().map(Some).collect();
        let modules = self
            .order
            .iter()
            .map(|&at| {
                let mut module = found[at].take().expect("each file has one place");
                for target in &mut module.targets {
                    *target = places[*target];
                }
                module
            })
            .collect();
        Loaded {
            modules,
            entry: places[0],
        }
    }
}
