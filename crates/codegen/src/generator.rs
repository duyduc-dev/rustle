//! The state of code generation, and writing lines of text.

use crate::program::MARK_END;
use crate::program::MARK_START;
use crate::recursion;
use crate::unions;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use tsrs_checker::typed::{Stmt, Type};

/// How `break` and `continue` must be written inside one particular loop or
/// `switch`.
#[derive(Clone)]
pub(crate) struct LoopLabels {
    /// Set when `break` must name what it leaves.
    pub(crate) on_break: Option<String>,
    /// Set when `continue` must be written another way, as this statement.
    pub(crate) on_continue: Option<String>,
}

pub(crate) struct Generator {
    pub(crate) file_name: String,
    pub(crate) out: String,
    /// Current indentation level.
    pub(crate) depth: usize,
    pub(crate) last_comment_line: usize,
    /// Innermost loop last.
    pub(crate) loops: Vec<LoopLabels>,
    pub(crate) loop_count: usize,
    /// Which helper functions the file needs.
    pub(crate) uses_to_i32: bool,
    pub(crate) uses_exact_i32: bool,
    pub(crate) uses_str: bool,
    pub(crate) uses_str_from_js: bool,
    pub(crate) uses_one_of: bool,
    pub(crate) uses_throw: bool,
    pub(crate) uses_str_to_js: bool,
    pub(crate) uses_div: bool,
    /// The file calls JavaScript through `js_sys`.
    pub(crate) uses_js: bool,
    /// The file has a `? :`.
    pub(crate) uses_conditional: bool,
    /// The number of each string literal, by its code units.
    pub(crate) literals: HashMap<Vec<u16>, usize>,
    /// The file calls `console.log`: the runtime's `__console`.
    pub(crate) uses_console: bool,
    /// The Rust types of the functions that may be printed.
    pub(crate) logged_functions: BTreeSet<String>,
    /// The helpers behind `Math` that the file calls.
    pub(crate) math_helpers: BTreeSet<&'static str>,
    pub(crate) uses_rem: bool,
    pub(crate) uses_array: bool,
    pub(crate) uses_cell: bool,
    pub(crate) uses_field: bool,
    pub(crate) uses_map: bool,
    pub(crate) uses_set: bool,
    pub(crate) uses_globals: bool,
    pub(crate) uses_rc: bool,
    pub(crate) uses_same: bool,
    pub(crate) uses_captured: bool,
    /// The enums for the unions in the file, by name.
    pub(crate) unions: BTreeMap<String, unions::UnionUse>,
    /// The names the source gives unions of objects.
    pub(crate) union_names: Vec<(String, Vec<String>)>,
    pub(crate) type_names: HashSet<String>,
    /// The `kind` of each object type that has one.
    pub(crate) tags: HashMap<String, String>,
    /// The type of each field, by object type and field name.
    pub(crate) field_types: HashMap<(String, String), Type>,
    /// Object types whose `kind` is read.
    pub(crate) kinds_asked: BTreeSet<String>,
    pub(crate) uses_chained: bool,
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
    pub(crate) in_constructor: bool,
    /// Where `this` is a local variable called `this`, not `self`.
    pub(crate) this_is_local: bool,
    pub(crate) in_closure: bool,
    /// The source line of the code being written.
    pub(crate) current_line: usize,
}

impl Generator {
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
            self.line(&format!("// from {}:{line}", self.file_name));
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
