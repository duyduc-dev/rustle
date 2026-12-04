//! A program: its types and functions.

use crate::typed::Files;
use crate::typed::Renamed;
use crate::typed::Stmt;
use crate::typed::Type;
use std::collections::HashSet;

#[derive(Debug)]
pub struct Program {
    /// The files, which say what each line number means.
    pub files: Files,
    /// The functions that some file imports under another name.
    pub aliased: HashSet<String>,
    /// The declarations that have another name here than in the source.
    pub renamed: Renamed,
    /// The `type` names given to unions of objects, with their members.
    pub union_names: Vec<(String, Vec<String>)>,
    pub enums: Vec<tsrs_frontend::ast::EnumDecl>,
    pub types: Vec<TypeDecl>,
    pub functions: Vec<Function>,
    /// The variables declared at the top of a file, with their types.
    pub globals: Vec<(String, Type)>,
    /// Gives them their first values.
    pub initializer: Option<Function>,
    /// The file mentions the page, so it can only run in a browser.
    pub uses_dom: bool,
    /// Does it have a `try`? If not, a thrown error stops the program.
    pub uses_try: bool,
    /// Each interface or base class a value is checked against, with the class
    /// it is checked for (`instanceof`, and what it narrows to).
    pub casts: Vec<(String, String)>,
}

/// An interface or a class. Both become a Rust struct.
#[derive(Debug)]
pub struct TypeDecl {
    pub name: String,
    /// The value of its `kind` property, if it has a literal one.
    pub tag: Option<String>,
    /// The property that holds it: `kind`, or `type`, `tag`, `status`, `variant`.
    pub tag_field: String,
    /// The tag is a boolean, written `ok: true`: `tag` is "true" or "false".
    pub tag_boolean: bool,
    /// Source line of the name.
    pub line: usize,
    pub fields: Vec<Field>,
    /// Set for every class, even one that declares none.
    pub constructor: Option<Function>,
    pub methods: Vec<Function>,
    /// For an interface: the interfaces it extends, as written.
    pub parents: Vec<String>,
    /// Every interface this is: those a class implements or an interface extends,
    /// and what they extend.
    pub implements: Vec<String>,
    /// For an interface: the classes that implement it. With any, the interface
    /// is a trait and a value of it is any of them.
    pub implementors: Vec<String>,
    /// A class that extends `Error`: its objects can be thrown, as an `Error`
    /// that holds the object.
    pub error: Option<String>,
}

impl TypeDecl {
    /// An interface that classes implement or others extend: a Rust trait.
    pub fn is_trait(&self) -> bool {
        self.constructor.is_none() && (!self.implementors.is_empty() || !self.parents.is_empty())
    }
}

#[derive(Debug)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub line: usize,
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub exported: bool,
    pub params: Vec<Param>,
    pub return_type: Type,
    pub body: Vec<Stmt>,
    /// Source line of the function's name.
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    /// Assigned to somewhere in the function.
    pub mutable: bool,
    /// Captured by an arrow function and also assigned: kept in a shared cell.
    pub shared: bool,
    /// For a parameter with a default value, the name of the function that works
    /// it out.
    pub default: Option<String>,
}

/// An arrow function used as a value, or passed straight to an array method.
#[derive(Debug, Clone)]
pub struct Arrow {
    /// Different for every arrow function in the file.
    pub id: usize,
    /// The source line it starts on.
    pub line: usize,
    pub params: Vec<Param>,
    pub return_type: Type,
    pub body: Vec<Stmt>,
    /// The outer variables it uses.
    pub captures: Vec<Capture>,
    pub uses_this: bool,
    /// The capture that is the arrow function itself, held weakly (see the same
    /// field of the frontend's `Arrow`).
    pub weak_self: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Capture {
    pub name: String,
    pub ty: Type,
    pub shared: bool,
}
