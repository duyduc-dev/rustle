//! `A | B` becomes an `enum` with one variant for each member, such as
//! `enum NumberOrString { Number(f64), String(Str) }`. The value carries which
//! one it is, which is what `typeof` asks.

use std::collections::BTreeSet;

use tsrs_checker::typed::{Expr, Type};

use crate::{Generator, is_copy};

/// What the file needs from one of its enums.
pub(crate) struct UnionUse {
    members: Vec<Type>,
    /// Variants that are taken out again after a check, by member position.
    accessed: BTreeSet<usize>,
    /// Turned into text.
    text: bool,
}

/// The variant holding a member.
fn variant(member: &Type) -> &'static str {
    match member {
        Type::Number => "Number",
        Type::I32 => "I32",
        Type::String => "String",
        Type::Boolean => "Boolean",
        _ => unreachable!("only these can be in a union"),
    }
}

/// The method that takes a member out.
fn accessor(member: &Type) -> String {
    format!("as_{}", variant(member).to_lowercase())
}

/// `NumberOrString`. The frontend keeps these names from being used for types.
fn enum_name(members: &[Type]) -> String {
    let variants: Vec<&str> = members.iter().map(variant).collect();
    variants.join("Or")
}

/// The member of `members` that a value of type `from` goes into.
fn target<'a>(from: &Type, members: &'a [Type]) -> Option<&'a Type> {
    members.iter().find(|member| *member == from).or_else(|| {
        // An `i32` can be a `number`.
        members
            .iter()
            .find(|member| *from == Type::I32 && **member == Type::Number)
    })
}

impl Generator {
    /// The name of the enum for a union, which is declared because it is used.
    pub(crate) fn union_type(&mut self, members: &[Type]) -> String {
        let name = enum_name(members);
        if members.contains(&Type::String) {
            self.uses_str = true;
        }
        self.unions.entry(name.clone()).or_insert_with(|| UnionUse {
            members: members.to_vec(),
            accessed: BTreeSet::new(),
            text: false,
        });
        name
    }

    /// A value seen as type `to`: put into a union, taken out of one, or moved
    /// between two. Either may also be able to be `null`.
    pub(crate) fn conversion(&mut self, value: &Expr, to: &Type) -> String {
        let from = &value.ty;
        match (from, to) {
            (Type::Nullable(from), Type::Nullable(to)) => {
                let value = self.expression(value);
                if from == to {
                    return value;
                }
                let body = self.converted_text("value".to_string(), from, to);
                format!("{value}.map(|value| {body})")
            }
            // The checker has proved that the value is there.
            (Type::Nullable(inner), to) => {
                let present = if matches!(to, Type::Union(_)) {
                    format!("{}.unwrap()", self.expression(value))
                } else if is_copy(from) {
                    format!("{}.unwrap()", self.borrowed(value))
                } else {
                    format!("{}.as_ref().unwrap()", self.borrowed(value))
                };
                self.converted_text(present, inner, to)
            }
            (from, Type::Nullable(to)) => {
                let value = self.expression(value);
                format!("Some({})", self.converted_text(value, from, to))
            }
            (from, to) => {
                // Taking a member out only reads the enum.
                let takes_out = matches!(from, Type::Union(_)) && !matches!(to, Type::Union(_));
                let value = if takes_out {
                    self.borrowed(value)
                } else {
                    self.expression(value)
                };
                self.converted_text(value, from, to)
            }
        }
    }

    /// `text`, of type `from`, as a `to`. Neither can be `null`.
    fn converted_text(&mut self, text: String, from: &Type, to: &Type) -> String {
        if from == to {
            return text;
        }
        match (from, to) {
            (Type::Union(from), Type::Union(to)) => {
                let source = self.union_type(from);
                let destination = self.union_type(to);
                let mut arms = String::new();
                let mut left_over = false;
                for member in from {
                    let Some(into) = target(member, to) else {
                        left_over = true;
                        continue;
                    };
                    let value = self.converted_text("value".to_string(), member, into);
                    arms.push_str(&format!(
                        "    {source}::{}(value) => {destination}::{}({value}),\n",
                        variant(member),
                        variant(into)
                    ));
                }
                // The checker has proved that it is none of these.
                if left_over {
                    arms.push_str("    _ => unreachable!(),\n");
                }
                format!("match {text} {{\n{arms}}}")
            }
            (Type::Union(from), to) => {
                // Taking out `to`, or the `i32` that is wanted as a `number`.
                let position = from
                    .iter()
                    .position(|member| member == to)
                    .or_else(|| from.iter().position(|member| *member == Type::I32))
                    .expect("the checker only takes out a member");
                let name = self.union_type(from);
                self.unions
                    .get_mut(&name)
                    .expect("just declared")
                    .accessed
                    .insert(position);
                let taken = format!("{text}.{}()", accessor(&from[position]));
                let member = from[position].clone();
                self.converted_text(taken, &member, to)
            }
            (from, Type::Union(to)) => {
                let name = self.union_type(to);
                let into = target(from, to).expect("the checker only puts in a member");
                let value = self.converted_text(text, from, into);
                format!("{name}::{}({value})", variant(into))
            }
            (Type::I32, Type::Number) => format!("f64::from({text})"),
            _ => unreachable!("no other types convert"),
        }
    }

    /// `typeof value === ...` on a union.
    pub(crate) fn type_check(&mut self, value: &Expr, member: &Type, negated: bool) -> String {
        let (inner, nullable) = match &value.ty {
            Type::Nullable(inner) => (&**inner, true),
            other => (other, false),
        };
        let Type::Union(members) = inner else {
            unreachable!("the checker only asks this of a union");
        };
        let name = self.union_type(members);
        let mut pattern = format!("{name}::{}(_)", variant(member));
        if nullable {
            pattern = format!("Some({pattern})");
        }
        let not = if negated { "!" } else { "" };
        format!("{not}matches!({}, {pattern})", self.borrowed(value))
    }

    /// A union in a template literal.
    pub(crate) fn union_text(&mut self, value: &Expr, members: &[Type]) -> String {
        let name = self.union_type(members);
        self.uses_str = true;
        self.unions.get_mut(&name).expect("just declared").text = true;
        format!("{}.to_text()", self.borrowed(value))
    }

    /// The enums the file uses, each with the methods it needs.
    pub(crate) fn union_declarations(&mut self) -> String {
        let mut text = String::new();
        let unions = std::mem::take(&mut self.unions);
        for (name, union) in &unions {
            let types: Vec<String> = union.members.iter().map(|m| self.type_text(m)).collect();
            let written: Vec<&str> = union
                .members
                .iter()
                .map(|member| match member {
                    Type::Number => "number",
                    Type::I32 => "i32",
                    Type::String => "string",
                    _ => "boolean",
                })
                .collect();
            // Without a string, the values can simply be copied.
            let copy = if union.members.contains(&Type::String) {
                ""
            } else {
                ", Copy"
            };
            text.push_str(&format!(
                "\n/// `{}`\n#[derive(Clone{copy})]\nenum {name} {{\n",
                written.join(" | ")
            ));
            for (member, ty) in union.members.iter().zip(&types) {
                text.push_str(&format!("    {}({ty}),\n", variant(member)));
            }
            text.push_str("}\n");

            let mut methods = Vec::new();
            for &position in &union.accessed {
                let member = &union.members[position];
                let read = if is_copy(member) {
                    "*value"
                } else {
                    "value.clone()"
                };
                methods.push(format!(
                    "    // Used where a check has shown which one it is.\n    \
                     fn {}(&self) -> {} {{\n        match self {{\n            \
                     {name}::{}(value) => {read},\n            \
                     _ => unreachable!(),\n        }}\n    }}\n",
                    accessor(member),
                    types[position],
                    variant(member)
                ));
            }
            if union.text {
                let arms: String = union
                    .members
                    .iter()
                    .map(|member| {
                        let value = if *member == Type::String {
                            "value.clone()"
                        } else {
                            "Str::from(*value)"
                        };
                        format!(
                            "            {name}::{}(value) => {value},\n",
                            variant(member)
                        )
                    })
                    .collect();
                methods.push(format!(
                    "    /// The text of whichever it is, as `${{value}}` writes it.\n    \
                     fn to_text(&self) -> Str {{\n        match self {{\n{arms}        }}\n    }}\n"
                ));
            }
            if !methods.is_empty() {
                text.push_str(&format!("\nimpl {name} {{\n{}}}\n", methods.join("\n")));
            }
        }
        text
    }
}
