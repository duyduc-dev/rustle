//! The generator at the start of a file.

use crate::generator::Generator;
use crate::objects::TraitInfo;
use crate::recursion;
use crate::statements::ready_early;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use tsrs_checker::typed::Program;

impl Generator {
    /// Nothing is written yet. What can be learned from the whole program is
    /// worked out here.
    pub(crate) fn new(program: &Program) -> Generator {
        let cyclic_types = recursion::types_in_cycles(program);
        let gc_types = cyclic_types.can_cycle();
        let traced_types = cyclic_types.lead_to_cycles();
        Generator {
            files: program.files.clone(),
            aliased: program.aliased.clone(),
            renamed: program.renamed.clone(),
            out: String::new(),
            depth: 0,
            last_comment_line: 0,
            loops: Vec::new(),
            named: Vec::new(),
            loop_count: 0,
            lent_count: 0,
            needs: HashSet::new(),
            uses_date: false,
            literals: HashMap::new(),
            logged_functions: BTreeSet::new(),
            json_targets: Vec::new(),
            math_helpers: BTreeSet::new(),
            enums: program
                .enums
                .iter()
                .map(|declared| (declared.name.clone(), declared.clone()))
                .collect(),
            enum_names: BTreeSet::new(),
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
            tag_booleans: program
                .types
                .iter()
                .filter(|declaration| declaration.tag_boolean)
                .map(|declaration| declaration.name.clone())
                .collect(),
            tag_fields: program
                .types
                .iter()
                .filter(|declaration| declaration.tag.is_some())
                .map(|declaration| (declaration.name.clone(), declaration.tag_field.clone()))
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
            uses_dom: program.uses_dom,
            page_types: BTreeSet::new(),
            holding_functions: recursion::types_holding_functions(program),
            class: None,
            recursive: recursion::functions_to_check(program),
            cyclic_types,
            gc_types,
            traits: program
                .types
                .iter()
                .filter(|declaration| declaration.is_trait())
                .map(|declaration| {
                    let members = declaration
                        .fields
                        .iter()
                        .map(|field| (field.name.clone(), field.ty.clone()))
                        .collect();
                    let info = TraitInfo {
                        members,
                        parents: declaration.parents.clone(),
                    };
                    (declaration.name.clone(), info)
                })
                .collect(),
            implementors: program
                .types
                .iter()
                .filter(|declaration| declaration.is_trait())
                .map(|declaration| (declaration.name.clone(), declaration.implementors.clone()))
                .collect(),
            casts: program.casts.clone(),
            weak_arrow: None,
            closure_preamble: Vec::new(),
            traced_types,
            in_constructor: false,
            this_is_local: false,
            in_closure: false,
            throwers: if program.uses_try {
                crate::throws::throwers(program)
            } else {
                HashSet::new()
            },
            uses_try: program.uses_try,
            result_function: false,
            tries: Vec::new(),
            finalizers: Vec::new(),
            try_count: 0,
            ready_early: program
                .initializer
                .as_ref()
                .map_or_else(HashSet::new, |function| ready_early(&function.body)),
            once: HashSet::new(),
            current_line: 0,
        }
    }
}
