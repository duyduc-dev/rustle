//! The typed tree: what the checker produces and `codegen` consumes.
//!
//! It looks like the parsed tree, with two differences: every expression knows
//! its type, and every type conversion is written out as its own node. Because
//! `codegen` only accepts these types, unchecked code cannot reach it.

pub use tsrs_frontend::ast::{AssignOp, BinaryOp, Type, UnaryOp};

#[derive(Debug)]
pub struct Program {
    pub file_name: String,
    pub functions: Vec<Function>,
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

#[derive(Debug)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    /// Assigned to somewhere in the function.
    pub mutable: bool,
}

#[derive(Debug)]
pub struct Stmt {
    pub line: usize,
    pub kind: StmtKind,
}

#[derive(Debug)]
pub enum StmtKind {
    Let {
        name: String,
        ty: Type,
        mutable: bool,
        value: Expr,
    },
    Assign {
        name: String,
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
    /// A function call whose result is ignored.
    Call(Expr),
    If {
        condition: Expr,
        then_body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    Loop {
        init: Vec<Stmt>,
        condition: Option<Expr>,
        update: Option<Box<Stmt>>,
        body: Vec<Stmt>,
    },
    /// `for (const name of iterable)`
    ForOf {
        name: String,
        mutable: bool,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    Block(Vec<Stmt>),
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
