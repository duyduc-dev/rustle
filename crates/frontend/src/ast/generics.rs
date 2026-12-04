//! Generic classes and interfaces: a copy of the declaration for each set of types.
//!
//! `Box<number>` is written `Type::Applied` until `Generics` rewrites it to
//! `Type::Object("Box__number")` and makes a declaration of that name, with
//! `number` in place of `T`. The rest of the compiler then sees only ordinary
//! classes and interfaces.

use crate::ast::retype::{Retype, map_type};
use crate::ast::substitute::substituted;
use crate::ast::{Annotation, Function, Pos, Program, Type, TypeDecl, type_name};
use std::collections::{HashMap, HashSet};

/// More copies than this means a declaration keeps asking for new ones, as
/// `class A<T> { next: A<T[]> }` does.
const LIMIT: usize = 200;

#[derive(Debug, Clone, Default)]
pub struct Generics {
    /// The generic declarations, by name.
    declarations: HashMap<String, TypeDecl>,
    /// The names of the copies made so far.
    made: HashSet<String>,
    /// Copies nobody has taken yet.
    fresh: Vec<TypeDecl>,
    /// For each copy: its name in the program, and how it is written in source.
    written: Vec<(String, String)>,
    /// For each copy, the generic declaration it is made from and the types.
    arguments: HashMap<String, (String, Vec<Type>)>,
    /// The generic declaration that went over `LIMIT`, if one did.
    pub overflowed: Option<(String, Pos)>,
    /// The first copy whose types make a key of a `Map` or `Set` that cannot be
    /// one (`Counter<number[]>`), as it is written, and where it is declared.
    pub bad_key: Option<(String, Pos)>,
    /// A class and an interface (both copies, or one of them) it implements, that
    /// have not yet been told of each other.
    links: Vec<(String, String)>,
}

impl Generics {
    pub fn new(declarations: Vec<TypeDecl>) -> Self {
        Generics {
            declarations: declarations
                .into_iter()
                .map(|declaration| (declaration.name.clone(), declaration))
                .collect(),
            ..Generics::default()
        }
    }

    /// The generic declaration of this name, if there is one.
    pub fn declaration(&self, name: &str) -> Option<&TypeDecl> {
        self.declarations.get(name)
    }

    pub fn is_empty(&self) -> bool {
        self.declarations.is_empty()
    }

    /// The copies made since the last call.
    pub fn take_fresh(&mut self) -> Vec<TypeDecl> {
        std::mem::take(&mut self.fresh)
    }

    /// The generic declaration a copy was made from, and its types.
    pub fn made_from(&self, copy: &str) -> Option<(&str, &[Type])> {
        let (name, args) = self.arguments.get(copy)?;
        Some((name, args))
    }

    /// Each copy with the generic declaration it is made from and the types.
    pub fn copies(&self) -> impl Iterator<Item = (&str, &TypeDecl, &[Type])> {
        self.arguments.iter().filter_map(|(copy, (name, args))| {
            Some((copy.as_str(), self.declarations.get(name)?, args.as_slice()))
        })
    }

    /// The name of each copy in the program, and as it is written: `Box<number>`.
    pub fn written(&self) -> &[(String, String)] {
        &self.written
    }

    /// `ty` with each generic type turned into the copy it names. One that still
    /// mentions a type parameter stays as it is, for the copy of a function or
    /// declaration to settle later.
    pub fn normalize(&mut self, ty: &Type) -> Type {
        map_type(ty, &mut |part| match part {
            Type::Applied(name, args)
                if self.declarations.contains_key(&name) && !args.iter().any(Type::has_param) =>
            {
                Type::Object(self.copy(&name, &args))
            }
            // Objects told apart by `kind`, once each has its copy.
            Type::Union(members) if members.iter().all(|m| matches!(m, Type::Object(_))) => {
                let mut names: Vec<String> = members
                    .into_iter()
                    .filter_map(|member| match member {
                        Type::Object(name) => Some(name),
                        _ => None,
                    })
                    .collect();
                names.sort();
                names.dedup();
                Type::Tagged(names)
            }
            other => other,
        })
    }

    /// The same for everything a function writes.
    pub fn function(&mut self, function: &mut Function) {
        Retype(&mut |ty| self.normalize(ty)).function(function);
    }

    /// The same for every type in the program, and `Program::types` gets the
    /// copies.
    pub fn program(&mut self, program: &mut Program) {
        if self.declarations.is_empty() {
            return;
        }
        let mut retype = Retype(&mut |ty| self.normalize(ty));
        for function in program
            .functions
            .iter_mut()
            .chain(&mut program.generics)
            .chain(&mut program.initializer)
            .chain(&mut program.unrun)
        {
            retype.function(function);
        }
        for declaration in &mut program.types {
            retype.declaration(declaration);
        }
        for global in &mut program.globals {
            if let Annotation::Written(ty) = &mut global.ty {
                *ty = (retype.0)(ty);
            }
        }
        // A class that is no copy may implement a generic interface too.
        let mut plain = std::mem::take(&mut program.types);
        for declaration in &mut plain {
            self.settle_implements(declaration);
        }
        let mut fresh = self.take_fresh();
        // Copies made by now may have been made by those above.
        fresh.append(&mut self.take_fresh());
        self.apply_links(&mut plain, &mut fresh);
        plain.append(&mut fresh);
        program.types = plain;
    }

    /// The name of the copy of `name` for these types, made if it is new.
    fn copy(&mut self, name: &str, args: &[Type]) -> String {
        let parts: Vec<String> = args.iter().map(|arg| mangled(&type_name(arg))).collect();
        let copy = format!("{name}__{}", parts.join("__"));
        if !self.made.insert(copy.clone()) {
            return copy;
        }
        self.arguments
            .insert(copy.clone(), (name.to_string(), args.to_vec()));
        if self.made.len() > LIMIT {
            let pos = self.declarations[name].pos;
            self.overflowed
                .get_or_insert_with(|| (name.to_string(), pos));
            return copy;
        }
        let mut declaration = self.declarations[name].clone();
        let types: HashMap<String, Type> = declaration
            .type_params
            .iter()
            .cloned()
            .zip(args.iter().cloned())
            .collect();
        declaration.name = copy.clone();
        declaration.type_params.clear();
        declaration.bounds.clear();
        Retype(&mut |ty| substituted(ty, &types)).declaration(&mut declaration);
        if self.bad_key.is_none() && has_bad_key_in(&mut declaration.clone()) {
            let shown: Vec<Type> = args.iter().map(|arg| self.shown(arg)).collect();
            let written = type_name(&Type::Applied(name.to_string(), shown));
            self.bad_key = Some((written, declaration.pos));
        }
        // Written in source, an argument that is itself a copy shows as such.
        let shown: Vec<Type> = args.iter().map(|arg| self.shown(arg)).collect();
        self.written.push((
            copy.clone(),
            type_name(&Type::Applied(name.to_string(), shown)),
        ));
        // The copy may name more copies, and itself.
        Retype(&mut |ty| self.normalize(ty)).declaration(&mut declaration);
        self.settle_implements(&mut declaration);
        self.fresh.push(declaration);
        copy
    }

    /// The generic interfaces a class implements are copies by now: they become
    /// what it `implements`, and each is to learn of the class.
    fn settle_implements(&mut self, declaration: &mut TypeDecl) {
        for ty in std::mem::take(&mut declaration.implements_applied) {
            if let Type::Object(interface) = ty {
                if !declaration.implements.contains(&interface) {
                    declaration.implements.push(interface.clone());
                }
                self.links.push((interface, declaration.name.clone()));
            }
        }
    }

    /// Tells each interface copy which classes implement it. For those in `types`
    /// (and `more`, which are copies not yet taken); returns the links that found
    /// no interface.
    pub fn apply_links(
        &mut self,
        types: &mut [TypeDecl],
        more: &mut [TypeDecl],
    ) -> Vec<(String, String)> {
        let mut missing = Vec::new();
        for (interface, class) in std::mem::take(&mut self.links) {
            let found = types
                .iter_mut()
                .chain(more.iter_mut())
                .find(|declaration| declaration.name == interface);
            match found {
                Some(found) => {
                    if !found.implementors.contains(&class) {
                        found.implementors.push(class);
                    }
                }
                None => missing.push((interface, class)),
            }
        }
        missing
    }

    /// A type with the names of the copies in it written as in source.
    fn shown(&self, ty: &Type) -> Type {
        map_type(ty, &mut |part| match part {
            Type::Object(name) => match self.written.iter().find(|(made, _)| *made == name) {
                Some((_, written)) => Type::Object(written.clone()),
                None => Type::Object(name),
            },
            other => other,
        })
    }
}

/// A type as part of a name: letters, digits and `_`.
fn mangled(written: &str) -> String {
    written
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// Can this type be the key of a `Map` or a member of a `Set`?
pub fn is_key(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Number
            | Type::I32
            | Type::Boolean
            | Type::String
            | Type::Text(_)
            | Type::Enum(_)
            | Type::Object(_)
    )
}

/// Does a type hold a `Map` or `Set` that its key cannot be used for?
pub fn has_bad_key(ty: &Type) -> bool {
    let mut found = false;
    map_type(ty, &mut |part| {
        if let Type::Map(key, _) | Type::Set(key) = &part {
            found |= !is_key(key);
        }
        part
    });
    found
}

fn has_bad_key_in(declaration: &mut TypeDecl) -> bool {
    let mut found = false;
    Retype(&mut |ty| {
        found |= has_bad_key(ty);
        ty.clone()
    })
    .declaration(declaration);
    found
}

/// The same for what a copy of a function writes.
pub fn function_has_bad_key(function: &Function) -> bool {
    let mut found = false;
    let mut copy = function.clone();
    Retype(&mut |ty| {
        found |= has_bad_key(ty);
        ty.clone()
    })
    .function(&mut copy);
    found
}
