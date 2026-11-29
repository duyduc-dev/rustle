//! `A | B` becomes an `enum` with one variant for each member, such as
//! `enum NumberOrString { Number(f64), String(Str) }`. The value carries which
//! one it is, which is what `typeof` and a `kind` property ask.

use std::collections::{BTreeMap, BTreeSet};

use tsrs_checker::typed::{Expr, ExprKind, Type};

use crate::{Generator, is_copy, rust_name};

/// What the file needs from one of its enums.
pub(crate) struct UnionUse {
    members: Vec<Type>,
    /// Variants that are taken out again after a check, by member position.
    accessed: BTreeSet<usize>,
    /// Turned into text.
    text: bool,
    /// Asked for its `kind`.
    kind: bool,
    /// Properties read from whichever object it holds, with their types.
    shared: BTreeMap<String, Type>,
}

/// The members of a union type, of either sort.
pub(crate) fn members_of(ty: &Type) -> Option<Vec<Type>> {
    match ty {
        Type::Union(members) => Some(members.clone()),
        Type::Tagged(names) => Some(names.iter().cloned().map(Type::Object).collect()),
        _ => None,
    }
}

/// The variant holding a member.
fn variant(member: &Type) -> String {
    match member {
        Type::Number => "Number".to_string(),
        Type::I32 => "I32".to_string(),
        Type::String => "String".to_string(),
        Type::Boolean => "Boolean".to_string(),
        Type::Object(name) => rust_name(name),
        _ => unreachable!("only these can be in a union"),
    }
}

/// The method that takes a member out.
fn accessor(member: &Type) -> String {
    match member {
        Type::Object(name) => format!("as_{name}"),
        other => format!("as_{}", variant(other).to_lowercase()),
    }
}

/// How a member is written in the source.
fn written(member: &Type) -> String {
    match member {
        Type::Number => "number".to_string(),
        Type::I32 => "i32".to_string(),
        Type::String => "string".to_string(),
        Type::Boolean => "boolean".to_string(),
        Type::Object(name) => name.clone(),
        _ => unreachable!("only these can be in a union"),
    }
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
    /// `NumberOrString`, or for objects the name the source gives the union.
    fn enum_name(&self, members: &[Type]) -> String {
        let objects: Vec<&String> = members
            .iter()
            .filter_map(|member| match member {
                Type::Object(name) => Some(name),
                _ => None,
            })
            .collect();
        let named = self
            .union_names
            .iter()
            .find(|(_, known)| known.iter().eq(objects.iter().copied()));
        if !objects.is_empty()
            && let Some((name, _)) = named
        {
            return rust_name(name);
        }
        let variants: Vec<String> = members.iter().map(written).collect();
        if objects.is_empty() {
            // The frontend keeps these names from being used for types.
            let variants: Vec<String> = members.iter().map(variant).collect();
            return variants.join("Or");
        }
        let joined = variants.join("Or");
        let taken = self.tags.contains_key(&joined)
            || self.type_names.contains(&joined)
            || self.union_names.iter().any(|(name, _)| *name == joined);
        // Source names cannot start with `__`.
        if taken { format!("__{joined}") } else { joined }
    }

    /// The name of the enum for a union, which is declared because it is used.
    pub(crate) fn union_type(&mut self, members: &[Type]) -> String {
        let name = self.enum_name(members);
        if members.contains(&Type::String) {
            self.uses_str = true;
        }
        self.unions.entry(name.clone()).or_insert_with(|| UnionUse {
            members: members.to_vec(),
            accessed: BTreeSet::new(),
            text: false,
            kind: false,
            shared: BTreeMap::new(),
        });
        // The variants of an object union hold objects.
        for member in members {
            if matches!(member, Type::Object(_)) {
                self.uses_rc = true;
            }
        }
        name
    }

    fn used(&mut self, members: &[Type]) -> &mut UnionUse {
        let name = self.union_type(members);
        self.unions.get_mut(&name).expect("just declared")
    }

    /// For an object taken out of a union that is only going to be read: a
    /// reference to it, such as `shape.as_Circle()`.
    pub(crate) fn lent_object(&mut self, value: &Expr, to: &Type) -> Option<String> {
        let Type::Object(_) = to else {
            return None;
        };
        let (inner, nullable) = match &value.ty {
            Type::Nullable(inner) => (&**inner, true),
            other => (other, false),
        };
        let members = members_of(inner)?;
        let position = members.iter().position(|member| member == to)?;
        self.used(&members).accessed.insert(position);
        let mut base = self.borrowed(value);
        if nullable {
            base.push_str(".as_ref().unwrap()");
        }
        Some(format!("{base}.{}()", accessor(to)))
    }

    /// A narrowed union has the same `kind`, and perhaps the same property, as
    /// the one it came from, which can then be asked without moving it into a
    /// smaller enum.
    fn unnarrowed<'a>(&self, object: &'a Expr, field: Option<(&str, &Type)>) -> &'a Expr {
        let ExprKind::Convert(whole) = &object.kind else {
            return object;
        };
        let (Type::Tagged(_), Type::Tagged(all)) = (&object.ty, &whole.ty) else {
            return object;
        };
        let everywhere = field.is_none_or(|(field, ty)| {
            all.iter().all(|member| {
                self.field_types.get(&(member.clone(), field.to_string())) == Some(ty)
            })
        });
        if everywhere { whole } else { object }
    }

    /// `object.kind`
    pub(crate) fn kind(&mut self, object: &Expr) -> String {
        self.uses_str = true;
        let object = self.unnarrowed(object, None);
        match (&object.ty, members_of(&object.ty)) {
            (_, Some(members)) => self.used(&members).kind = true,
            (Type::Object(name), None) => {
                self.kinds_asked.insert(name.clone());
            }
            _ => unreachable!("the checker only asks objects"),
        }
        format!("{}.kind()", self.borrowed(object))
    }

    /// A property that every member of a union has.
    pub(crate) fn shared_field(&mut self, object: &Expr, field: &str, ty: &Type) -> String {
        let object = self.unnarrowed(object, Some((field, ty)));
        let members = members_of(&object.ty).expect("the checker gives a union");
        // Registers whatever the property's type needs.
        self.type_text(ty);
        self.used(&members)
            .shared
            .insert(field.to_string(), ty.clone());
        format!("{}.get_{field}()", self.borrowed(object))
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
                let present = if members_of(to).is_some() {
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
                let takes_out = members_of(from).is_some() && members_of(to).is_none();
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
        match (members_of(from), members_of(to)) {
            (Some(from), Some(to)) => {
                let source = self.union_type(&from);
                let destination = self.union_type(&to);
                let mut arms = String::new();
                let mut left_over = false;
                for member in &from {
                    let Some(into) = target(member, &to) else {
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
            (Some(from), None) => {
                // Taking out `to`, or the `i32` that is wanted as a `number`.
                let position = from
                    .iter()
                    .position(|member| member == to)
                    .or_else(|| from.iter().position(|member| *member == Type::I32))
                    .expect("the checker only takes out a member");
                self.used(&from).accessed.insert(position);
                let mut taken = format!("{text}.{}()", accessor(&from[position]));
                if matches!(to, Type::Object(_)) {
                    taken = format!("Rc::clone({taken})");
                }
                self.converted_text(taken, &from[position], to)
            }
            (None, Some(to)) => {
                let name = self.union_type(&to);
                let into = target(from, &to).expect("the checker only puts in a member");
                let value = self.converted_text(text, from, into);
                format!("{name}::{}({value})", variant(into))
            }
            (None, None) if *from == Type::I32 && *to == Type::Number => {
                format!("f64::from({text})")
            }
            (None, None) => unreachable!("no other types convert"),
        }
    }

    /// `typeof value === ...` or `value.kind === ...` on a union.
    pub(crate) fn type_check(&mut self, value: &Expr, member: &Type, negated: bool) -> String {
        let (inner, nullable) = match &value.ty {
            Type::Nullable(inner) => (&**inner, true),
            other => (other, false),
        };
        let members = members_of(inner).expect("the checker only asks this of a union");
        let name = self.union_type(&members);
        let mut pattern = format!("{name}::{}(_)", variant(member));
        if nullable {
            pattern = format!("Some({pattern})");
        }
        let not = if negated { "!" } else { "" };
        format!("{not}matches!({}, {pattern})", self.borrowed(value))
    }

    /// A union in a template literal.
    pub(crate) fn union_text(&mut self, value: &Expr, members: &[Type]) -> String {
        self.uses_str = true;
        self.used(members).text = true;
        format!("{}.to_text()", self.borrowed(value))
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
                let read = format!("object.{}.get()", rust_name(field));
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

    /// The `kind` of an object type, as a `Str`.
    fn tag_text(&self, member: &Type) -> String {
        let Type::Object(name) = member else {
            unreachable!("only objects have a kind");
        };
        format!("Str::new({:?})", self.tags[name])
    }
}

/// The arms of a `match` over every variant. `arm` gives what to bind and what
/// to produce.
fn arms(name: &str, members: &[Type], arm: impl Fn(&Type) -> (&'static str, String)) -> String {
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
