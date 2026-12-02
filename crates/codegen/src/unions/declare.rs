//! The enum declarations and their methods.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::types::is_copy;
use crate::unions::accessor;
use crate::unions::variant;
use crate::unions::written;
use tsrs_checker::typed::Type;

/// The arms of a `match` over every variant. `arm` gives what to bind and what
/// to produce.
pub(crate) fn arms(
    name: &str,
    members: &[Type],
    mut arm: impl FnMut(&Type) -> (&'static str, String),
) -> String {
    members
        .iter()
        .map(|member| {
            let (binding, value) = arm(member);
            format!(
                "            {name}::{}({binding}) => {value},\n",
                variant(member)
            )
        })
        .collect()
}

impl Generator {
    /// How the cycle collector walks a union that holds objects it walks.
    fn union_trace(&self, name: &str, members: &[Type]) -> String {
        let walked: Vec<&Type> = members
            .iter()
            .filter(|member| self.holds_traced(member))
            .collect();
        if walked.is_empty() {
            return String::new();
        }
        let mut text = format!(
            "\nimpl __rt::Trace for {name} {{\n    fn trace(&self, visit: &mut dyn __rt::Visit) {{\n        match self {{\n"
        );
        for member in &walked {
            text.push_str(&format!(
                "            {name}::{}(value) => __rt::Trace::trace(value, visit),\n",
                variant(member)
            ));
        }
        if walked.len() < members.len() {
            text.push_str("            _ => {}\n");
        }
        text.push_str("        }\n    }\n}\n");
        text
    }

    /// The enums the file uses, each with the methods it needs, and the `kind`
    /// methods of object types.
    pub(crate) fn union_declarations(&mut self) -> String {
        let mut text = String::new();
        let unions = std::mem::take(&mut self.unions);
        for (name, union) in &unions {
            let types: Vec<String> = union.members.iter().map(|m| self.type_text(m)).collect();
            let source: Vec<String> = union.members.iter().map(written).collect();
            // Numbers and booleans can simply be copied.
            let copy = if union.members.iter().all(is_copy) {
                ", Copy"
            } else {
                ""
            };
            text.push_str(&format!(
                "\n/// `{}`\n#[derive(Clone{copy})]\nenum {name} {{\n",
                source.join(" | ")
            ));
            for (member, ty) in union.members.iter().zip(&types) {
                text.push_str(&format!("    {}({ty}),\n", variant(member)));
            }
            text.push_str("}\n");
            text.push_str(&self.union_trace(name, &union.members));

            let mut methods = Vec::new();
            for &position in &union.accessed {
                let member = &union.members[position];
                // An object is only lent: copying its handle is up to the user.
                let read = match member {
                    Type::Object(_) => "value",
                    other if is_copy(other) => "*value",
                    _ => "value.clone()",
                };
                let reference = match member {
                    Type::Object(_) => "&",
                    _ => "",
                };
                methods.push(format!(
                    "    // Used where a check has shown which one it is.\n    \
                     fn {}(&self) -> {reference}{} {{\n        match self {{\n            \
                     {name}::{}(value) => {read},\n            \
                     _ => unreachable!(),\n        }}\n    }}\n",
                    accessor(member),
                    types[position],
                    variant(member)
                ));
            }
            if union.text {
                let arms = arms(name, &union.members, |member| {
                    let value = if *member == Type::String {
                        "value.clone()"
                    } else {
                        "Str::from(*value)"
                    };
                    ("value", value.to_string())
                });
                methods.push(format!(
                    "    /// The text of whichever it is, as `${{value}}` writes it.\n    \
                     fn to_text(&self) -> Str {{\n        match self {{\n{arms}        }}\n    }}\n"
                ));
            }
            if union.kind {
                let arms = arms(name, &union.members, |member| ("_", self.tag_text(member)));
                methods.push(format!(
                    "    fn kind(&self) -> Str {{\n        match self {{\n{arms}        }}\n    }}\n"
                ));
            }
            for (field, ty) in &union.shared {
                let returns = self.type_text(ty);
                // Only plain objects are in unions, so an optional property is
                // kept in two layers.
                let flat = if ty.is_undefinable() {
                    ".flatten()"
                } else {
                    ""
                };
                let read = format!("object.{}.get(){flat}", rust_name(field));
                let arms = arms(name, &union.members, |_| ("object", read.clone()));
                methods.push(format!(
                    "    // Every member has this property.\n    \
                     fn get_{field}(&self) -> {returns} {{\n        \
                     match self {{\n{arms}        }}\n    }}\n"
                ));
            }
            if !methods.is_empty() {
                text.push_str(&format!("\nimpl {name} {{\n{}}}\n", methods.join("\n")));
            }
        }
        for name in std::mem::take(&mut self.kinds_asked) {
            let tag = self.tag_text(&Type::Object(name.clone()));
            text.push_str(&format!(
                "\nimpl {} {{\n    fn kind(&self) -> Str {{\n        {tag}\n    }}\n}}\n",
                rust_name(&name)
            ));
        }
        text
    }
}
