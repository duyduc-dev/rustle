//! The state of code generation, and writing lines of text.

use crate::needs::Need;
use crate::objects::TraitInfo;
use crate::program::MARK_END;
use crate::program::MARK_START;
use crate::recursion;
use crate::unions;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use tsrs_checker::typed::{Files, Renamed, Stmt, Type};

/// How `break` and `continue` must be written inside one particular loop or
/// `switch`.
#[derive(Clone)]
pub(crate) struct LoopLabels {
    /// Set when `break` must name what it leaves.
    pub(crate) on_break: Option<String>,
    /// Set when `continue` must be written another way, as this statement.
    pub(crate) on_continue: Option<String>,
}

/// How to leave, or go on with, a loop that has a label in the source.
#[derive(Clone)]
pub(crate) struct NamedLoop {
    pub(crate) label: String,
    pub(crate) break_to: String,
    pub(crate) continue_to: String,
}

pub(crate) struct Generator {
    pub(crate) files: Files,
    /// The functions that some file imports under another name.
    pub(crate) aliased: HashSet<String>,
    /// The declarations that have another name here than in the source.
    pub(crate) renamed: Renamed,
    pub(crate) out: String,
    /// Current indentation level.
    pub(crate) depth: usize,
    pub(crate) last_comment_line: usize,
    /// Innermost loop last.
    pub(crate) loops: Vec<LoopLabels>,
    /// The loops around with a label in the source, innermost last.
    pub(crate) named: Vec<NamedLoop>,
    pub(crate) loop_count: usize,
    /// How many items of arrays have been lent, which names the next one.
    pub(crate) lent_count: usize,
    /// What the code written so far relies on.
    pub(crate) needs: HashSet<Need>,
    /// Does the program have a `Date`?
    pub(crate) uses_date: bool,
    /// The number of each string literal, by its code units.
    pub(crate) literals: HashMap<Vec<u16>, usize>,
    /// The Rust types of the functions that may be printed.
    pub(crate) logged_functions: BTreeSet<String>,
    /// The types that `JSON.parse` is to make.
    pub(crate) json_targets: Vec<Type>,
    /// The helpers behind `Math` that the file calls.
    pub(crate) math_helpers: BTreeSet<&'static str>,
    /// The enums, by their names in the program.
    pub(crate) enums: HashMap<String, tsrs_checker::typed::EnumDecl>,
    /// The enums whose member names are looked up by value, and so need a function.
    pub(crate) enum_names: BTreeSet<String>,
    /// The enums for the unions in the file, by name.
    pub(crate) unions: BTreeMap<String, unions::UnionUse>,
    /// The names the source gives unions of objects.
    pub(crate) union_names: Vec<(String, Vec<String>)>,
    pub(crate) type_names: HashSet<String>,
    /// The `kind` of each object type that has one.
    pub(crate) tags: HashMap<String, String>,
    /// The property that holds the tag of each of those types.
    pub(crate) tag_fields: HashMap<String, String>,
    /// The types whose tag is a boolean.
    pub(crate) tag_booleans: HashSet<String>,
    /// The type of each field, by object type and field name.
    pub(crate) field_types: HashMap<(String, String), Type>,
    /// Object types whose `kind` is read.
    pub(crate) kinds_asked: BTreeSet<String>,
    /// The program runs in a page.
    pub(crate) uses_dom: bool,
    /// The browser types the file names.
    pub(crate) page_types: BTreeSet<&'static str>,
    /// The object types through which a function can be reached.
    pub(crate) holding_functions: HashSet<String>,
    /// The class whose methods are being written.
    pub(crate) class: Option<String>,
    /// Recursive functions that start with a stack check.
    pub(crate) recursive: HashSet<String>,
    /// Types whose objects can form chains.
    pub(crate) cyclic_types: recursion::CyclicTypes,
    /// The object types whose objects can be part of a cycle: each is registered
    /// with the cycle collector when made.
    pub(crate) gc_types: HashSet<String>,
    /// The interfaces that classes implement: each is a Rust trait, and a value of
    /// one is an `Rc<dyn Trait>`.
    pub(crate) traits: HashMap<String, TraitInfo>,
    /// The classes that implement each trait, for the checks `instanceof` makes.
    pub(crate) implementors: HashMap<String, Vec<String>>,
    /// The checks `instanceof` makes: the interface, and the class asked for.
    pub(crate) casts: Vec<(String, String)>,
    /// The arrow function being written as a listener, and the elements it holds
    /// that are held weakly: see `rt-web/src/web/weak.rs`.
    pub(crate) weak_arrow: Option<(usize, Vec<String>)>,
    /// Lines that start the body of the closure written next.
    pub(crate) closure_preamble: Vec<String>,
    /// Those, and the types that lead to them: the collector walks these.
    pub(crate) traced_types: HashSet<String>,
    pub(crate) in_constructor: bool,
    /// Where `this` is a local variable called `this`, not `self`.
    pub(crate) this_is_local: bool,
    pub(crate) in_closure: bool,
    /// The functions that can pass an error on to their caller: they return a
    /// `Result`.
    pub(crate) throwers: HashSet<String>,
    /// Does the program have a `try`?
    pub(crate) uses_try: bool,
    /// Is the function being written one of them?
    pub(crate) result_function: bool,
    /// The labels of the `try` bodies around the code, innermost last.
    pub(crate) tries: Vec<usize>,
    /// The `finally` blocks around the code, innermost last, each with the number of
    /// `tries` around it: a `return` runs them first.
    pub(crate) finalizers: Vec<(Vec<tsrs_checker::typed::Stmt>, usize)>,
    pub(crate) try_count: usize,
    /// The variables of the top level that have their values before any function
    /// can run.
    pub(crate) ready_early: HashSet<String>,
    /// Those read once for the loop being written.
    pub(crate) once: HashSet<String>,
    /// The source line of the code being written.
    pub(crate) current_line: usize,
}

impl Generator {
    pub(crate) fn need(&mut self, need: Need) {
        self.needs.insert(need);
    }

    pub(crate) fn has(&self, need: Need) -> bool {
        self.needs.contains(&need)
    }

    /// Writes one line, or several if the text has newlines, at the current
    /// indentation.
    pub(crate) fn line(&mut self, text: &str) {
        for part in text.split('\n') {
            if !part.is_empty() {
                for _ in 0..self.depth {
                    self.out.push_str("    ");
                }
                self.out.push_str(part);
            }
            self.out.push('\n');
        }
    }

    /// Records that the Rust written from here on comes from this source line.
    pub(crate) fn mark(&mut self, source_line: usize) {
        self.current_line = source_line;
        self.out
            .push_str(&format!("{MARK_START}{source_line}{MARK_END}"));
    }

    /// Writes `// from file.ts:12`, once per source line.
    pub(crate) fn source_comment(&mut self, line: usize) {
        if line != self.last_comment_line {
            let (file, number) = self.files.place(line);
            let comment = format!("// from {}:{number}", file.name);
            self.line(&comment);
            self.last_comment_line = line;
        }
    }

    /// Writes statements one level deeper than the current one.
    pub(crate) fn block(&mut self, statements: &[Stmt]) {
        self.depth += 1;
        for statement in statements {
            self.statement(statement);
        }
        self.depth -= 1;
    }
}
