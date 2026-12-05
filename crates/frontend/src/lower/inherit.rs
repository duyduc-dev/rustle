//! `extends`: an interface has the members of its parents, and is each of them.

use crate::ast::{Field, Type, TypeDecl, substituted, type_name};
use crate::diagnostic::Diagnostic;
use crate::lower::Lowered;
use std::collections::HashMap;

/// Gives each interface the members of what it extends, and every type the list
/// of all the interfaces it is. `path` is for the errors.
pub(crate) fn inherit(types: &mut [TypeDecl], args: &Args, path: &str) -> Lowered<()> {
    let index: HashMap<String, usize> = types
        .iter()
        .enumerate()
        .map(|(at, declaration)| (declaration.name.clone(), at))
        .collect();
    let mut state = vec![Visit::New; types.len()];
    // The interface each member of each interface was first declared in.
    let mut owners: Vec<HashMap<String, String>> = vec![HashMap::new(); types.len()];
    for at in 0..types.len() {
        visit(at, types, (&index, args), &mut state, &mut owners, path)?;
    }
    // A class is also what the interfaces it implements extend, all the way up.
    let direct: Vec<Vec<String>> = types
        .iter()
        .map(|declaration| {
            declaration
                .implements
                .iter()
                .chain(&declaration.parents)
                .cloned()
                .collect()
        })
        .collect();
    let closures: Vec<Vec<String>> = (0..types.len())
        .map(|at| {
            let mut all: Vec<String> = Vec::new();
            let mut work = direct[at].clone();
            while let Some(name) = work.pop() {
                if !all.contains(&name) {
                    work.extend(direct[index[&name]].iter().cloned());
                    all.push(name);
                }
            }
            all.sort();
            all
        })
        .collect();
    for (declaration, closure) in types.iter_mut().zip(closures) {
        declaration.implements = closure;
    }
    Ok(())
}

/// The types written after a parent (`B<number>`), by the names of child and parent.
pub(crate) type Args = HashMap<(String, String), Vec<Type>>;

#[derive(Clone, Copy, PartialEq)]
enum Visit {
    New,
    Going,
    Done,
}

fn visit(
    at: usize,
    types: &mut [TypeDecl],
    (index, args): (&HashMap<String, usize>, &Args),
    state: &mut [Visit],
    owners: &mut [HashMap<String, String>],
    path: &str,
) -> Lowered<()> {
    let name = types[at].name.clone();
    let error = |message: String| Diagnostic::new(path, types[at].pos, message);
    match state[at] {
        Visit::Done => return Ok(()),
        Visit::Going => return Err(error(format!("interface `{name}` extends itself"))),
        Visit::New => {}
    }
    state[at] = Visit::Going;
    let parents = types[at].parents.clone();
    let mut fields: Vec<Field> = Vec::new();
    let mut owner: HashMap<String, String> = HashMap::new();
    for parent in &parents {
        let up = index[parent];
        visit(up, types, (index, args), state, owners, path)?;
        let given = args.get(&(name.clone(), parent.clone()));
        let wanted = &types[up].type_params;
        if given.map_or(0, Vec::len) != wanted.len() {
            let message = match (given, wanted.is_empty()) {
                (Some(_), true) => format!("`{parent}` is not generic"),
                _ => format!(
                    "`{parent}` takes {} type argument{}",
                    wanted.len(),
                    if wanted.len() == 1 { "" } else { "s" }
                ),
            };
            return Err(Diagnostic::new(path, types[at].pos, message));
        }
        let types_of: HashMap<String, Type> = wanted
            .iter()
            .cloned()
            .zip(given.cloned().unwrap_or_default())
            .collect();
        for field in &types[up].fields {
            let mut field = field.clone();
            field.ty = substituted(&field.ty, &types_of);
            let from = owners[up][&field.name].clone();
            match owner.get(&field.name) {
                Some(seen) if *seen != from => {
                    let message = format!(
                        "interface `{name}` gets `{}` from both `{seen}` and `{from}`",
                        field.name
                    );
                    return Err(Diagnostic::new(path, types[at].pos, message));
                }
                // The same member by two ways, which may give it two types.
                Some(_)
                    if fields
                        .iter()
                        .any(|have| have.name == field.name && have.ty != field.ty) =>
                {
                    let message = format!(
                        "interface `{name}` gets `{}` with two different types",
                        field.name
                    );
                    return Err(Diagnostic::new(path, types[at].pos, message));
                }
                Some(_) => {}
                None => {
                    owner.insert(field.name.clone(), from);
                    fields.push(field);
                }
            }
        }
    }
    for field in std::mem::take(&mut types[at].fields) {
        match fields.iter().position(|have| have.name == field.name) {
            // A method may give back the interface itself where its parent gives
            // the parent: what a method returning `this` does.
            Some(at_field) if gives_self(&fields[at_field].ty, &field.ty, &name) => {
                fields[at_field] = field;
            }
            Some(have) if fields[have].ty != field.ty => {
                let have = &fields[have];
                let message = format!(
                    "interface `{name}` extends `{}`, but `{}` is `{}` there and `{}` here",
                    owner[&field.name],
                    field.name,
                    type_name(&have.ty),
                    type_name(&field.ty)
                );
                return Err(Diagnostic::new(path, types[at].pos, message));
            }
            Some(_) => {}
            None => {
                owner.insert(field.name.clone(), name.clone());
                fields.push(field);
            }
        }
    }
    types[at].fields = fields;
    // A generic parent is not a type of its own: its members were copied above, and
    // `C extends B<number>` is not also a `B<number>`.
    let kept: Vec<String> = parents
        .iter()
        .filter(|parent| types[index[*parent]].type_params.is_empty())
        .cloned()
        .collect();
    types[at].parents = kept;
    owners[at] = owner;
    state[at] = Visit::Done;
    Ok(())
}

/// Is `now` the method `before` with the interface `name` as what it gives back?
fn gives_self(before: &Type, now: &Type, name: &str) -> bool {
    match (before, now) {
        (
            Type::Function {
                params: a,
                returns: before,
            },
            Type::Function {
                params: b,
                returns: now,
            },
        ) => {
            a == b
                && matches!((&**before, &**now), (Type::Object(parent), Type::Object(own))
                    if own == name && parent != own)
        }
        _ => false,
    }
}
