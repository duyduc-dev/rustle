//! Statements.

use crate::ast::AssignOp;
use crate::ast::BindingId;
use crate::ast::Expr;
use crate::ast::Pos;
use crate::ast::Type;

/// The type of a variable being declared.
#[derive(Debug, Clone, PartialEq)]
pub enum Annotation {
    /// As the source writes it.
    Written(Type),
    /// Not written: it is the type of the first value. For a `const`, a literal
    /// stays that literal.
    FromValue { constant: bool },
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub pos: Pos,
    pub kind: StmtKind,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    /// `let` or `const`.
    Let {
        id: BindingId,
        name: String,
        ty: Annotation,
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
    /// Assignment to a variable declared at the top of the file.
    AssignGlobal {
        name: String,
        op: AssignOp,
        value: Expr,
    },
    AssignElement {
        object: Expr,
        index: Expr,
        op: AssignOp,
        value: Expr,
    },
    /// `delete record[key];`
    Delete {
        object: Expr,
        index: Expr,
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
        /// `name: for (...)`, which `break name` and `continue name` mean.
        label: Option<String>,
    },
    /// `for (const name of iterable)`
    /// One name of `const { a, b }: T = value`. Its type is that of the value.
    Part {
        id: BindingId,
        name: String,
        value: Expr,
    },
    ForOf {
        id: BindingId,
        name: String,
        /// For `for (const [key, value] of map)`: `value`, with `id` and `name`
        /// for the key.
        second: Option<(BindingId, String)>,
        iterable: Expr,
        body: Vec<Stmt>,
        label: Option<String>,
    },
    Block(Vec<Stmt>),
    /// `switch (subject)` or `switch (subject.kind)`, where `subject` is a
    /// variable.
    Switch {
        /// Different for every `switch` in the file.
        id: usize,
        subject: Box<Expr>,
        /// The property of the subject that is switched on (`kind`, `type`, ...),
        /// or `None` for the subject itself.
        on_kind: Option<String>,
        /// With `on_kind`: a variable the checker may copy `subject.kind` into, when
        /// the subject is no union but an object with a plain `kind` property.
        plain: Option<(BindingId, String)>,
        cases: Vec<Case>,
    },
    Break,
    Continue,
    /// `break name;` and `continue name;`, aimed at a labeled loop around.
    BreakTo(String),
    ContinueTo(String),
    Return(Option<Expr>),
    /// An error that stops the program, which the program itself makes: `error` is
    /// the name of a built-in error class.
    Stop {
        error: &'static str,
        message: Box<Expr>,
    },
    /// `throw error;`: an `Error`, thrown to the nearest `catch`.
    Throw(Box<Expr>),
    /// `try { body } catch (name) { handler }`
    Try {
        body: Vec<Stmt>,
        catch: Catch,
    },
    /// `try { ... } finally { finalizer }`: the `body` is the `try` (with its `catch`
    /// as a `Try` inside it), and `finalizer` runs however the body is left.
    Finally {
        body: Vec<Stmt>,
        finalizer: Vec<Stmt>,
    },
}

/// The `catch` of a `try`.
#[derive(Debug, Clone)]
pub struct Catch {
    /// The caught error, if the `catch` names it.
    pub binding: Option<(BindingId, String)>,
    pub body: Vec<Stmt>,
}

/// What one `case` names.
#[derive(Debug, Clone)]
pub enum Label {
    Text(String),
    /// A number written as such, perhaps after `-`.
    Number(f64),
}

/// The cases that share one body, such as `case "a": case "b": ...`.
#[derive(Debug, Clone)]
pub struct Case {
    pub tags: Vec<(Label, Pos)>,
    /// `default:` is one of the labels. Only the last case can have it.
    pub is_default: bool,
    pub body: Vec<Stmt>,
    pub pos: Pos,
}
