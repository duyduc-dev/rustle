//! The lowerer at the start of a program.

use crate::ast::Renamed;
use crate::lower::{BUILTINS, Lowerer};
use crate::scope::FileScope;
use std::collections::{HashMap, HashSet};

impl Lowerer {
    pub(crate) fn new(files: Vec<FileScope>, entry: usize) -> Lowerer {
        Lowerer {
            files,
            current: entry,
            entry,
            taken: HashSet::new(),
            renamed: Renamed::default(),
            aliased: HashSet::new(),
            function_names: BUILTINS.iter().map(|name| name.to_string()).collect(),
            generic_functions: HashSet::new(),
            type_params: Vec::new(),
            const_functions: HashMap::new(),
            used_by_others: HashSet::new(),
            in_const_function: None,
            initializer_calls: false,
            globals: HashMap::new(),
            global_types: HashMap::new(),
            substitutes: Vec::new(),
            in_initializer: false,
            copies: Vec::new(),
            default_functions: Vec::new(),
            types: HashMap::new(),
            superclass: HashMap::new(),
            bases: HashSet::new(),
            lowered_classes: HashMap::new(),
            class_interfaces: HashMap::new(),
            ctor_ids: HashMap::new(),
            extra_types: Vec::new(),
            base_of_current: None,
            super_calls: Vec::new(),
            super_first: false,
            super_done: false,
            first_id: 0,
            statics: HashMap::new(),
            current_class: None,
            in_static: false,
            in_literal_method: false,
            in_class: false,
            scopes: Vec::new(),
            next_id: 0,
            reassigned: HashSet::new(),
            loop_depth: 0,
            try_bases: Vec::new(),
            switch_depth: 0,
            switch_count: 0,
            tags: HashMap::new(),
            pending_aliases: HashSet::new(),
            generic_types: HashMap::new(),
            aliases: HashMap::new(),
            union_names: Vec::new(),
            enums: Vec::new(),
            waiting: std::cell::Cell::new(false),
            closures: Vec::new(),
            captured: HashSet::new(),
            assigned_by_closures: HashSet::new(),
            arrow_count: 0,
            uses_dom: std::cell::Cell::new(false),
        }
    }
}
