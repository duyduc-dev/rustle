//! A program: its types, functions and variables.

use crate::ast::Annotation;
use crate::ast::Expr;
use crate::ast::Files;
use crate::ast::Renamed;
use crate::ast::Stmt;
use crate::ast::Type;
use std::collections::HashSet;

/// Identifies one declared variable or parameter inside a function. Two
/// variables with the same name in different scopes get different ids.
pub type BindingId = usize;

/// A place in the source, both numbers starting at 1. Lines are counted through
/// all the files of the program, see `Files`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pos {
    pub line: usize,
    /// Counted in characters, not bytes.
    pub column: usize,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub files: Files,
    /// Interfaces and classes.
    pub types: Vec<TypeDecl>,
    /// The enums.
    pub enums: Vec<EnumDecl>,
    /// The `type` names given to unions of objects, with their members.
    pub union_names: Vec<(String, Vec<String>)>,
    pub functions: Vec<Function>,
    /// The generic functions, which are only copied for a call.
    pub generics: Vec<Function>,
    /// The generic classes and interfaces, and the copies made of them so far.
    pub generic_types: crate::ast::Generics,
    /// The variables declared at the top of a file.
    pub globals: Vec<Global>,
    /// Gives those variables their first values, in order. It runs when the
    /// program is loaded.
    pub initializer: Option<Function>,
    /// The same for files that are imported only for their types. They never
    /// run, so this is only checked.
    pub unrun: Option<Function>,
    /// The functions that some file imports under another name.
    pub aliased: HashSet<String>,
    /// The declarations that have another name here than in the source.
    pub renamed: Renamed,
    /// The file mentions the page, so it can only run in a browser.
    pub uses_dom: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TypeKind {
    /// `interface X { ... }` or `type X = { ... }`: made with an object literal.
    Interface,
    /// Made with `new`.
    Class,
}

#[derive(Debug, Clone)]
pub struct TypeDecl {
    pub name: String,
    pub kind: TypeKind,
    /// The value of a property declared as `kind: "..."`, which is the same in
    /// every object of this type and tells the members of a union apart. It is
    /// not one of the `fields`.
    pub tag: Option<String>,
    /// The name of the property that holds the tag: `kind` or another of
    /// `TAG_NAMES`. Only meaningful when there is a `tag`.
    pub tag_field: String,
    /// The tag is `true` or `false` (written `ok: true`), not a text: its `tag` is
    /// "true" or "false".
    pub tag_boolean: bool,
    pub pos: Pos,
    pub fields: Vec<Field>,
    /// Only classes have one, and it is optional.
    pub constructor: Option<Function>,
    pub methods: Vec<Method>,
    /// `T` and `U` of `class Box<T, U>`. A generic declaration is only copied.
    pub type_params: Vec<String>,
    /// `T extends X` of `class Box<T extends X>`: each type parameter with a
    /// constraint, and the type it must be. Checked for each copy.
    pub bounds: Vec<(String, Type)>,
    /// For an interface: the interfaces it `extends`, as written.
    pub parents: Vec<String>,
    /// Every interface this is: for a class, those it `implements` and what they
    /// extend; for an interface, what it extends, all the way up.
    pub implements: Vec<String>,
    /// The generic interfaces a class implements, as written (`Repo<T>`). Once a
    /// copy of the class is made, each is the interface's copy, and is moved
    /// into `implements`.
    pub implements_applied: Vec<Type>,
    /// For an interface: the classes that implement it. With any, a value of the
    /// interface can be any of them.
    pub implementors: Vec<String>,
    /// For a class that `extends Error` (or `RangeError`, `TypeError`): that
    /// base. Its object can be thrown, and a `catch` can ask for it back.
    pub error: Option<String>,
}

impl TypeDecl {
    /// Is this an interface that classes implement or other interfaces extend? A
    /// value of one is any of those, so it is a Rust trait.
    pub fn is_trait(&self) -> bool {
        self.kind == TypeKind::Interface
            && (!self.implementors.is_empty() || !self.parents.is_empty())
    }
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub pos: Pos,
    pub readonly: bool,
    pub private: bool,
    /// `count: number = 0` in a class.
    pub initializer: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct Method {
    pub private: bool,
    /// For a `get` or a `set`: what is read or written by calling it.
    pub accessor: Option<Accessor>,
    pub function: Function,
}

#[derive(Debug, Clone)]
pub struct Accessor {
    pub property: String,
    /// `set`, not `get`.
    pub setter: bool,
}

/// `const` or `let` at the top of the file.
#[derive(Debug, Clone)]
pub struct Global {
    pub name: String,
    pub ty: Annotation,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    /// `<T, U>` of a generic function, which is not checked as it is but once for
    /// each set of types that a call gives them.
    pub type_params: Vec<String>,
    /// What a type parameter `extends`, for those that say.
    pub bounds: Vec<(String, Type)>,
    pub exported: bool,
    pub params: Vec<Param>,
    pub return_type: Type,
    pub body: Vec<Stmt>,
    /// Where the function's name is.
    pub pos: Pos,
    /// Variables and parameters that are assigned to after their declaration.
    /// Rust needs `mut` on exactly these.
    pub reassigned: HashSet<BindingId>,
    /// Variables and parameters that an arrow function inside uses from outside
    /// itself.
    pub captured: HashSet<BindingId>,
    /// Variables that an arrow function assigns although they are declared outside
    /// it. Their value can change during any call.
    pub assigned_by_closures: HashSet<BindingId>,
}

/// An arrow function.
#[derive(Debug, Clone)]
pub struct Arrow {
    /// Different for every arrow function in the file.
    pub id: usize,
    /// The type of one in `untyped` means nothing.
    pub params: Vec<Param>,
    /// The parameters that write no type.
    pub untyped: HashSet<BindingId>,
    /// As written.
    pub return_type: Option<Type>,
    /// Written `=> expression`: `body` returns it, unless it is an assignment or
    /// the return type is written as `void`.
    pub concise: bool,
    pub body: Vec<Stmt>,
    /// The outer variables it uses, in the order first used.
    pub captures: Vec<(BindingId, String)>,
    pub uses_this: bool,
    /// For a local function that calls itself, and is only ever called: the name
    /// it is held by. Its own handle to itself need not keep it alive.
    pub weak_self: Option<String>,
    pub pos: Pos,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub id: BindingId,
    pub name: String,
    pub ty: Type,
    /// For a parameter with a default value, the name of the function that works
    /// it out.
    pub default: Option<String>,
    /// `...name: T[]`: the last parameter, which takes all the arguments left.
    pub rest: bool,
}

/// `enum Name { A, B = 5, C }` or `enum Name { A = "a" }`. It is a type; the values
/// are numbers or texts, and a member is written `Name.A`.
#[derive(Debug, Clone)]
pub struct EnumDecl {
    pub name: String,
    /// The members hold texts, and not numbers.
    pub text: bool,
    pub members: Vec<EnumMember>,
}

#[derive(Debug, Clone)]
pub struct EnumMember {
    pub name: String,
    pub value: EnumValue,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EnumValue {
    Number(i32),
    Text(String),
}
