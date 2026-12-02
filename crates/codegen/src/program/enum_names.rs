//! `Color[value]`: a function for each numeric enum that is looked up by value.

use crate::generator::Generator;
use crate::names::rust_name;
use tsrs_checker::typed::EnumValue;

/// The name of the function that gives a member's name from its value.
pub(crate) fn enum_name_function(enum_name: &str) -> String {
    format!("__enum_name_{}", rust_name(enum_name))
}

impl Generator {
    /// A function for each enum that is looked up, giving the name of the member
    /// that has the number, or nothing. Where two members have the same value, the
    /// later one is the name, as in JavaScript.
    pub(crate) fn enum_name_functions(&mut self) {
        let names: Vec<String> = self.enum_names.iter().cloned().collect();
        for name in names {
            let Some(declared) = self.enums.get(&name) else {
                continue;
            };
            let mut arms = Vec::new();
            for member in declared.members.iter().rev() {
                if let EnumValue::Number(value) = member.value {
                    // The first of the later ones wins.
                    if !arms.iter().any(|(seen, _): &(i32, String)| *seen == value) {
                        arms.push((value, member.name.clone()));
                    }
                }
            }
            arms.reverse();
            let mut text = format!(
                "\nfn {}(value: f64) -> Option<Str> {{\n",
                enum_name_function(&name)
            );
            for (value, member) in arms {
                text.push_str(&format!(
                    "    if value == {value}.0 {{\n        return Some(Str::ascii({member:?}));\n    }}\n"
                ));
            }
            text.push_str("    None\n}\n");
            self.out.push_str(&text);
        }
    }
}
