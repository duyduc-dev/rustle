//! Our own syntax tree.
//!
//! It can only describe what tsrs supports, so later stages never have to deal
//! with unsupported syntax. A Rust `enum` whose variants carry data is like a
//! TS discriminated union, and `match` is like an exhaustive `switch` on it.

use std::collections::HashSet;

/// Identifies one declared variable or parameter inside a function. Two
/// variables with the same name in different scopes get different ids.
pub type BindingId = usize;

/// A place in the source file, both numbers starting at 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pos {
    pub line: usize,
    /// Counted in characters, not bytes.
    pub column: usize,
}

#[derive(Debug)]
pub struct Program {
    pub file_name: String,
    /// Interfaces and classes.
    pub types: Vec<TypeDecl>,
    /// The `type` names given to unions of objects, with their members.
    pub union_names: Vec<(String, Vec<String>)>,
    pub functions: Vec<Function>,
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

#[derive(Debug)]
pub struct TypeDecl {
    pub name: String,
    pub kind: TypeKind,
    /// The value of a property declared as `kind: "..."`, which is the same in
    /// every object of this type and tells the members of a union apart. It is
    /// not one of the `fields`.
    pub tag: Option<String>,
    pub pos: Pos,
    pub fields: Vec<Field>,
    /// Only classes have one, and it is optional.
    pub constructor: Option<Function>,
    pub methods: Vec<Method>,
}

#[derive(Debug)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub pos: Pos,
    pub readonly: bool,
    pub private: bool,
    /// `count: number = 0` in a class.
    pub initializer: Option<Expr>,
}

#[derive(Debug)]
pub struct Method {
    pub private: bool,
    pub function: Function,
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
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

/// A result of `typeof` that can be checked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TypeTag {
    Number,
    String,
    Boolean,
}

/// An arrow function.
#[derive(Debug)]
pub struct Arrow {
    /// Different for every arrow function in the file.
    pub id: usize,
    pub params: Vec<Param>,
    pub return_type: Type,
    pub body: Vec<Stmt>,
    /// The outer variables it uses, in the order first used.
    pub captures: Vec<(BindingId, String)>,
    pub uses_this: bool,
    pub pos: Pos,
}

#[derive(Debug)]
pub struct Param {
    pub id: BindingId,
    pub name: String,
    pub ty: Type,
}

// Not `Copy`: an array type holds its element type, so copying one is an explicit
// `.clone()`.
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    /// A 64-bit float, like a JS number.
    Number,
    /// A 32-bit signed integer.
    I32,
    Boolean,
    String,
    /// `T[]`, holding `T`.
    Array(Box<Type>),
    /// An interface or class, by name.
    Object(String),
    /// `T | null`, holding `T`.
    Nullable(Box<Type>),
    /// `A | B`: two or more of `number`, `i32`, `string` and `boolean`, always
    /// in that order, and never both number types.
    Union(Vec<Type>),
    /// Two or more object types told apart by their `kind`, by name, in
    /// alphabetical order.
    Tagged(Vec<String>),
    /// `(a: A, b: B) => R`
    Function {
        params: Vec<Type>,
        returns: Box<Type>,
    },
    /// `HTMLElement`, an element of the page.
    Element,
    /// `HTMLInputElement`, an `<input>` element. It is also an `HTMLElement`.
    Input,
    /// `KeyboardEvent`, what a `keydown` listener receives.
    KeyboardEvent,
    /// Only valid as a return type.
    Void,
}

#[derive(Debug)]
pub struct Stmt {
    pub pos: Pos,
    pub kind: StmtKind,
}

#[derive(Debug)]
pub enum StmtKind {
    /// `let` or `const`.
    Let {
        id: BindingId,
        name: String,
        ty: Type,
        value: Expr,
    },
    /// `x = v`, `x += v`, and also `x++` (stored as `x += 1`).
    Assign {
        id: BindingId,
        name: String,
        op: AssignOp,
        value: Expr,
    },
    /// `object[index] = value`, and `object[index] += value` and friends.
    AssignElement {
        object: Expr,
        index: Expr,
        op: AssignOp,
        value: Expr,
    },
    /// `object.field = value`, and `object.field += value` and friends.
    AssignField {
        object: Expr,
        field: String,
        op: AssignOp,
        value: Expr,
    },
    /// A function call whose result is ignored.
    Call(Expr),
    If {
        condition: Expr,
        then_body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    /// Both `while` and `for`. A `while` has no `init` and no `update`.
    Loop {
        init: Vec<Stmt>,
        condition: Option<Expr>,
        // `Box` puts the value on the heap. A type cannot directly contain
        // itself in Rust, because its size would be infinite.
        update: Option<Box<Stmt>>,
        body: Vec<Stmt>,
    },
    /// `for (const name of iterable)`
    ForOf {
        id: BindingId,
        name: String,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    Block(Vec<Stmt>),
    /// `switch (subject.kind)`, where `subject` is a variable.
    Switch {
        /// Different for every `switch` in the file.
        id: usize,
        subject: Box<Expr>,
        cases: Vec<Case>,
    },
    Break,
    Continue,
    Return(Option<Expr>),
}

/// The cases that share one body, such as `case "a": case "b": ...`.
#[derive(Debug)]
pub struct Case {
    pub tags: Vec<(String, Pos)>,
    /// `default:` is one of the labels. Only the last case can have it.
    pub is_default: bool,
    pub body: Vec<Stmt>,
    pub pos: Pos,
}

#[derive(Debug)]
pub struct Expr {
    pub pos: Pos,
    pub kind: ExprKind,
}

#[derive(Debug)]
pub enum ExprKind {
    /// A numeric literal. Whether it is an `i32` or a `number` depends on where
    /// it is used, which the checker decides.
    Number(f64),
    Boolean(bool),
    /// A string literal, as UTF-16 code units.
    String(Vec<u16>),
    /// `[a, b, c]`
    Array(Vec<Expr>),
    /// `` `a${x}b` ``. There is always one more text than there are values.
    Template {
        texts: Vec<Vec<u16>>,
        values: Vec<Expr>,
    },
    Arrow(Box<Arrow>),
    /// `typeof value === "tag"`, or `!==` when `negated`.
    TypeofIs {
        value: Box<Expr>,
        tag: TypeTag,
        negated: bool,
    },
    /// A function declared at the top level, used as a value.
    FunctionValue(String),
    /// A call of a function value, such as `callback(1)` or `list[0]()`.
    Apply {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    /// `object.property`, including `.length`.
    Member {
        object: Box<Expr>,
        property: String,
    },
    /// `document.getElementById(...)` or `document.createElement(...)`.
    Document {
        op: DomOp,
        args: Vec<Expr>,
    },
    /// `this` inside a class.
    This,
    Null,
    /// `left ?? right`
    Coalesce {
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// `{ name: value, ... }`
    Object(Vec<Property>),
    /// `new Class(args)`
    New {
        class: String,
        args: Vec<Expr>,
    },
    /// `object[index]`
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    /// `object.method(args)`
    MethodCall {
        object: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },
    Variable {
        id: BindingId,
        name: String,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        callee: String,
        args: Vec<Expr>,
    },
}

/// One entry of an object literal.
#[derive(Debug)]
pub struct Property {
    pub name: String,
    pub pos: Pos,
    pub value: Expr,
}

/// Something done to the page. The first two start from `document`; the checker
/// finds the others, which are about an element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DomOp {
    GetElementById,
    CreateElement,
    /// `parent.appendChild(child)`
    AppendChild,
    /// `element.remove()`
    Remove,
    GetAttribute,
    SetAttribute,
    RemoveAttribute,
    /// `element.property`
    Read(ElementProperty),
    /// `element.property = value`
    Write(ElementProperty),
    /// `element.property += value`
    Append(ElementProperty),
    /// `element.addEventListener(event, listener)`. `with_event` is set when the
    /// listener receives the event.
    Listen {
        event: EventKind,
        with_event: bool,
    },
    /// `event.key`
    Key,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ElementProperty {
    TextContent,
    ClassName,
    Id,
    /// Of an input.
    Value,
    /// Of an input.
    Checked,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventKind {
    Click,
    Input,
    Change,
    Keydown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnaryOp {
    Negate,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AssignOp {
    Set,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}
