//! The generator at the start of a file.

use crate::generator::Generator;
use crate::recursion;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use tsrs_checker::typed::Program;

impl Generator {
    /// Nothing is written yet. What can be learned from the whole program is
    /// worked out here.
    pub(crate) fn new(program: &Program, file_name: String) -> Generator {
        Generator {
            out: String::new(),
            depth: 0,
            last_comment_line: 0,
            loops: Vec::new(),
            loop_count: 0,
            uses_to_i32: false,
            uses_exact_i32: false,
            uses_str: false,
            uses_str_from_js: false,
            uses_one_of: false,
            uses_throw: false,
            uses_str_to_js: false,
            uses_div: false,
            uses_js: false,
            uses_conditional: false,
            literals: HashMap::new(),
            uses_console: false,
            logged_functions: BTreeSet::new(),
            math_helpers: BTreeSet::new(),
            uses_rem: false,
            uses_array: false,
            uses_cell: false,
            uses_field: false,
            uses_map: false,
            uses_set: false,
            uses_globals: false,
            uses_rc: false,
            uses_same: false,
            uses_captured: false,
            unions: BTreeMap::new(),
            union_names: program.union_names.clone(),
            type_names: program
                .types
                .iter()
                .map(|declaration| declaration.name.clone())
                .collect(),
            tags: program
                .types
                .iter()
                .filter_map(|declaration| {
                    Some((declaration.name.clone(), declaration.tag.clone()?))
                })
                .collect(),
            field_types: program
                .types
                .iter()
                .flat_map(|declaration| {
                    declaration.fields.iter().map(|field| {
                        let key = (declaration.name.clone(), field.name.clone());
                        (key, field.ty.clone())
                    })
                })
                .collect(),
            kinds_asked: BTreeSet::new(),
            uses_chained: false,
            uses_dom: program.uses_dom,
            page_types: BTreeSet::new(),
            holding_functions: recursion::types_holding_functions(program),
            class: None,
            recursive: recursion::functions_to_check(program),
            cyclic_types: recursion::types_in_cycles(program),
            in_constructor: false,
            this_is_local: false,
            in_closure: false,
            current_line: 0,
            file_name,
        }
    }
}
