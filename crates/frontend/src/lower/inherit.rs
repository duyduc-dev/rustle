//! `extends`: an interface has the members of its parents, and is each of them.

use crate::ast::{Field, TypeDecl, type_name};
use crate::diagnostic::Diagnostic;
use crate::lower::Lowered;
use std::collections::HashMap;

/// Gives each interface the members of what it extends, and every type the list
/// of all the interfaces it is. `path` is for the errors.
pub(crate) fn inherit(types: &mut [TypeDecl], path: &str) -> Lowered<()> {
    let index: HashMap<String, usize> = types
        .iter()
        .enumerate()
        .map(|(at, declaration)| (declaration.name.clone(), at))
        .collect();
    let mut state = vec![Visit::New; types.len()];
    // The interface each member of each interface was first declared in.
    let mut owners: Vec<HashMap<String, String>> = vec![HashMap::new(); types.len()];
    for at in 0..types.len() {
        visit(at, types, &index, &mut state, &mut owners, path)?;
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

#[derive(Clone, Copy, PartialEq)]
enum Visit {
    New,
    Going,
    Done,
}

fn visit(
    at: usize,
    types: &mut [TypeDecl],
    index: &HashMap<String, usize>,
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
        visit(up, types, index, state, owners, path)?;
        for field in &types[up].fields {
            let from = owners[up][&field.name].clone();
            match owner.get(&field.name) {
                Some(seen) if *seen != from => {
                    let message = format!(
                        "interface `{name}` gets `{}` from both `{seen}` and `{from}`",
                        field.name
                    );
                    return Err(Diagnostic::new(path, types[at].pos, message));
                }
                Some(_) => {}
                None => {
                    owner.insert(field.name.clone(), from);
                    fields.push(field.clone());
                }
            }
        }
    }
    for field in std::mem::take(&mut types[at].fields) {
        match fields.iter().find(|have| have.name == field.name) {
            Some(have) if have.ty != field.ty => {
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
    owners[at] = owner;
    state[at] = Visit::Done;
    Ok(())
}
