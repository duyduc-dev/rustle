//! The lowerer at the start of a file.

use crate::diagnostic::LineIndex;
use crate::lower::{BUILTINS, Lowerer};
use std::collections::{HashMap, HashSet};

impl Lowerer {
    pub(crate) fn new(positions: LineIndex) -> Lowerer {
        Lowerer {
            positions,
            function_names: BUILTINS.iter().map(|name| name.to_string()).collect(),
            globals: HashMap::new(),
            global_types: HashMap::new(),
            substitutes: Vec::new(),
            in_initializer: false,
            copies: Vec::new(),
            default_functions: Vec::new(),
            types: HashMap::new(),
            in_class: false,
            scopes: Vec::new(),
            next_id: 0,
            reassigned: HashSet::new(),
            loop_depth: 0,
            switch_depth: 0,
            switch_count: 0,
            tags: HashMap::new(),
            pending_aliases: HashSet::new(),
            aliases: HashMap::new(),
            union_names: Vec::new(),
            waiting: std::cell::Cell::new(false),
            closures: Vec::new(),
            captured: HashSet::new(),
            assigned_by_closures: HashSet::new(),
            arrow_count: 0,
            uses_dom: std::cell::Cell::new(false),
        }
    }
}
