//! Types whose objects can form long chains.

use crate::recursion::Graph;
use crate::recursion::in_cycles;
use crate::recursion::reaches;
use std::collections::HashSet;
use tsrs_checker::typed::{Program, Type};

/// The object types through which a function can be reached.
pub(crate) fn types_holding_functions(program: &Program) -> HashSet<String> {
    let mut holding = HashSet::new();
    // Each round may find types that lead to the ones found before.
    loop {
        let found = holding.len();
        for declaration in &program.types {
            let fields = &declaration.fields;
            if fields
                .iter()
                .any(|field| holds_functions(&field.ty, &holding))
            {
                holding.insert(declaration.name.clone());
            }
        }
        if holding.len() == found {
            return holding;
        }
    }
}

/// Can a value of this type lead to a function value?
pub(crate) fn holds_functions(ty: &Type, holding: &HashSet<String>) -> bool {
    match ty {
        Type::Function { .. } => true,
        Type::Object(name) => holding.contains(name),
        Type::Tagged(names) => names.iter().any(|name| holding.contains(name)),
        Type::Array(inner, _) | Type::Nullable(inner, _) => holds_functions(inner, holding),
        Type::Map(_, value) | Type::Record(value, _) => holds_functions(value, holding),
        Type::Tuple(items) => items.iter().any(|item| holds_functions(item, holding)),
        _ => false,
    }
}

/// Which types can refer to themselves through their fields.
#[derive(Clone)]
pub(crate) struct CyclicTypes {
    /// For each type, the types its fields mention.
    pub(crate) mentions: Graph,
}

pub(crate) fn types_in_cycles(program: &Program) -> CyclicTypes {
    let mentions = program
        .types
        .iter()
        .map(|declaration| {
            let mentioned = declaration
                .fields
                .iter()
                .flat_map(|field| objects_inside(&field.ty))
                .map(str::to_string)
                .collect();
            (declaration.name.clone(), mentioned)
        })
        .collect();
    CyclicTypes { mentions }
}

/// The object types a type holds, however deeply.
pub(crate) fn objects_inside(ty: &Type) -> Vec<&str> {
    match ty {
        Type::Object(name) => vec![name],
        Type::Tagged(names) => names.iter().map(String::as_str).collect(),
        Type::Array(inner, _)
        | Type::Nullable(inner, _)
        | Type::Set(inner)
        | Type::Record(inner, _) => objects_inside(inner),
        Type::Map(key, value) => {
            let mut found = objects_inside(key);
            found.extend(objects_inside(value));
            found
        }
        Type::Tuple(items) => items.iter().flat_map(objects_inside).collect(),
        _ => Vec::new(),
    }
}

impl CyclicTypes {
    /// The types whose objects can be part of a cycle of objects: those that can
    /// refer to themselves through their fields.
    pub(crate) fn can_cycle(&self) -> HashSet<String> {
        in_cycles(&self.mentions)
    }

    /// Those, and the types that lead to them.
    pub(crate) fn lead_to_cycles(&self) -> HashSet<String> {
        let cycling = self.can_cycle();
        self.mentions
            .keys()
            .filter(|name| {
                cycling.contains(*name) || cycling.iter().any(|c| reaches(&self.mentions, name, c))
            })
            .cloned()
            .collect()
    }

    /// Is the field a plain link to the next object of the same type?
    pub(crate) fn is_self_link(owner: &str, field: &Type) -> bool {
        matches!(field, Type::Nullable(held, _) if matches!(&**held, Type::Object(name) if name == owner))
    }

    /// Can this field of `owner` hold more objects that lead back to `owner`?
    /// Only a nullable, array or union field can: any other would have to hold an
    /// object that existed first. A union may have a member that ends the chain.
    pub(crate) fn continues_chain(&self, owner: &str, field: &Type) -> bool {
        if !matches!(
            field,
            Type::Nullable(..) | Type::Array(..) | Type::Tagged(_)
        ) {
            return false;
        }
        objects_inside(field)
            .into_iter()
            .any(|held| held == owner || reaches(&self.mentions, held, owner))
    }
}
