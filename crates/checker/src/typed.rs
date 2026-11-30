//! The typed tree: what the checker produces and `codegen` consumes.
//!
//! It looks like the parsed tree, with two differences: every expression knows
//! its type, and every type conversion is written out as its own node. Because
//! `codegen` only accepts these types, unchecked code cannot reach it.

pub use tsrs_frontend::ast::{
    AssignOp, BinaryOp, DomOp, ElementProperty, EventKind, Type, UnaryOp,
};

#[derive(Debug)]
pub struct Program {
    pub file_name: String,
    /// The `type` names given to unions of objects, with their members.
    pub union_names: Vec<(String, Vec<String>)>,
    pub types: Vec<TypeDecl>,
    pub functions: Vec<Function>,
    /// The file mentions the page, so it can only run in a browser.
    pub uses_dom: bool,
}

/// An interface or a class. Both become a Rust struct.
#[derive(Debug)]
pub struct TypeDecl {
    pub name: String,
    /// The value of its `kind` property, if it has a literal one.
    pub tag: Option<String>,
    /// Source line of the name.
    pub line: usize,
    pub fields: Vec<Field>,
    /// Set for every class, even one that declares none.
    pub constructor: Option<Function>,
    pub methods: Vec<Function>,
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
}

#[derive(Debug, Clone)]
pub struct Capture {
    pub name: String,
    pub ty: Type,
    pub shared: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArrayMethod {
    Map,
    Filter,
    ForEach,
    Reduce,
    Some,
    Every,
    FindIndex,
}

/// The cases of a `switch` that share one body.
#[derive(Debug, Clone)]
pub struct Case {
    /// The members of the union that lead here.
    pub members: Vec<String>,
    pub is_default: bool,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub line: usize,
    pub kind: StmtKind,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Let {
        name: String,
        ty: Type,
        mutable: bool,
        shared: bool,
        value: Expr,
    },
    Assign {
        name: String,
        shared: bool,
        op: AssignOp,
        value: Expr,
    },
    /// `object[index] op value`
    AssignElement {
        object: Expr,
        index: Expr,
        op: AssignOp,
        value: Expr,
    },
    /// `object.field op value`
    AssignField {
        object: Expr,
        field: String,
        op: AssignOp,
        value: Expr,
    },
    /// In a constructor: every field now has a value, so `this` can be created.
    Construct {
        class: String,
        fields: Vec<(String, Expr)>,
    },
    /// A function call whose result is ignored.
    Call(Expr),
    If {
        condition: Expr,
        then_body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    Loop {
        /// Shared loop variables, which get a fresh cell each time around, as
        /// `let` does in JS.
        rebind: Vec<String>,
        init: Vec<Stmt>,
        condition: Option<Expr>,
        update: Option<Box<Stmt>>,
        body: Vec<Stmt>,
    },
    /// `for (const name of iterable)`
    ForOf {
        name: String,
        mutable: bool,
        shared: bool,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    Block(Vec<Stmt>),
    /// `switch (subject.kind)`
    Switch {
        /// The variable, with its declared type.
        subject: Expr,
        cases: Vec<Case>,
        /// Some case always matches.
        exhaustive: bool,
    },
    Break,
    Continue,
    Return(Option<Expr>),
}

// `Clone` lets codegen build `a[i] + v` out of the parts of `a[i] += v`.
#[derive(Debug, Clone)]
pub struct Expr {
    pub ty: Type,
    pub kind: ExprKind,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    /// A literal of type `number`.
    Number(f64),
    /// A literal of type `i32`.
    Integer(i32),
    Boolean(bool),
    Variable(String),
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
    /// An `i32` used as a `number`. Never loses precision.
    Widen(Box<Expr>),
    /// `toI32(x)`: a `number` converted to an `i32`.
    ToI32(Box<Expr>),
    /// A string literal, as UTF-16 code units.
    String(Vec<u16>),
    /// Two or more strings joined, from `+` or a template literal.
    Concat(Vec<Expr>),
    /// A number or boolean turned into a string.
    ToStr(Box<Expr>),
    /// `s.length` of a string or an array.
    Length(Box<Expr>),
    /// `[a, b, c]`
    ArrayLiteral(Vec<Expr>),
    /// `array[index]`
    ElementAt {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    /// `array.push(value)`
    Push {
        object: Box<Expr>,
        value: Box<Expr>,
    },
    /// `array.pop()`
    Pop(Box<Expr>),
    /// `this`
    This,
    /// A variable kept in a shared cell: reading it takes the current value.
    SharedVariable(String),
    Arrow(Box<Arrow>),
    /// A top-level function used as a value.
    FunctionRef(String),
    /// A call of a function value.
    Apply {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    /// `array.map(callback)` and the like.
    ArrayCall {
        object: Box<Expr>,
        method: ArrayMethod,
        callback: Box<Expr>,
        /// The type of the callback's index parameter, if it has one.
        index: Option<Type>,
        /// The starting value of `reduce`.
        initial: Option<Box<Expr>>,
    },
    /// Something done to the page. For all but the `document` operations, the
    /// first argument is the element.
    Dom {
        op: DomOp,
        args: Vec<Expr>,
    },
    /// `null`
    Null,
    /// A `T` used where a `T | null` is needed.
    Wrap(Box<Expr>),
    /// A `T | null` that has been proved not to be null, used as a `T`.
    Unwrap(Box<Expr>),
    /// An `i32 | null` used as a `number | null`.
    WidenNullable(Box<Expr>),
    /// The `kind` of an object, or of whichever object a union holds.
    Kind(Box<Expr>),
    /// A property that every member of a union of objects has.
    SharedField {
        object: Box<Expr>,
        field: String,
    },
    /// A value seen as another type, where a union is involved: put into a
    /// union, taken out of one after a check, or moved between two. The type of
    /// the whole says what it becomes.
    Convert(Box<Expr>),
    /// `typeof value === ...`: is the union `value` holding a `member`? Or is it
    /// not, when `negated`.
    IsType {
        value: Box<Expr>,
        member: Type,
        negated: bool,
    },
    /// `value === null`, or `value !== null` when `negated`.
    IsNull {
        value: Box<Expr>,
        negated: bool,
    },
    /// `left ?? right`. `right` is evaluated only if `left` is null.
    Coalesce {
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// An object literal, with its fields in the order written.
    ObjectLiteral {
        name: String,
        fields: Vec<(String, Expr)>,
    },
    /// `object.field`
    Field {
        object: Box<Expr>,
        field: String,
    },
    /// `new Class(args)`
    New {
        class: String,
        args: Vec<Expr>,
    },
    /// `object.method(args)` on a class instance.
    MethodCall {
        object: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },
    /// `s[index]`
    CharAt {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    /// `s.slice(start, end)`
    Slice {
        object: Box<Expr>,
        start: Option<Box<Expr>>,
        end: Option<Box<Expr>>,
    },
}
