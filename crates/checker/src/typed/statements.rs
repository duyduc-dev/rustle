//! Statements.

use crate::typed::AssignOp;
use crate::typed::Expr;
use crate::typed::Type;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArrayMethod {
    Map,
    Filter,
    ForEach,
    Reduce,
    ReduceRight,
    FlatMap,
    Some,
    Every,
    FindIndex,
    FindLast,
    FindLastIndex,
    Find,
    /// Its callback compares two items.
    Sort,
    /// `forEach` of a map or a set, whose callback takes a value and a key.
    EachEntry,
}

/// A variable that a loop sets each time around.
#[derive(Debug, Clone)]
pub struct LoopVariable {
    pub name: String,
    pub mutable: bool,
    pub shared: bool,
}

/// The cases of a `switch` that share one body.
#[derive(Debug, Clone)]
pub struct Case {
    /// The members of the union, or the texts, that lead here.
    pub members: Vec<String>,
    /// The numbers that lead here.
    pub numbers: Vec<f64>,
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
    /// `let i = 0` of a loop whose counter stays whole: `value.is_whole()`.
    LetCounter {
        name: String,
        value: Expr,
    },
    /// `i++` and the like, where `i` is such a counter.
    StepCounter {
        name: String,
        step: i32,
    },
    Assign {
        name: String,
        shared: bool,
        op: AssignOp,
        value: Expr,
    },
    /// `object[index] op value`
    /// Gives a variable at the top of the file a new value.
    AssignGlobal {
        name: String,
        value: Expr,
    },
    AssignElement {
        object: Expr,
        index: Expr,
        op: AssignOp,
        value: Expr,
    },
    /// `tuple[0] = value`
    AssignTupleItem {
        object: Expr,
        at: usize,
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
        /// `name: for (...)`
        label: Option<String>,
    },
    /// `for (const name of iterable)`
    ForOf {
        /// For a loop over the pairs of a map: the variable for the value, `name`
        /// being the key.
        second: Option<LoopVariable>,
        name: String,
        mutable: bool,
        shared: bool,
        iterable: Expr,
        body: Vec<Stmt>,
        label: Option<String>,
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
    /// `break name;` and `continue name;`, aimed at the loop with that label.
    BreakTo(String),
    ContinueTo(String),
    Return(Option<Expr>),
    /// An error that the program makes and that stops it.
    Stop {
        error: &'static str,
        message: Expr,
    },
    /// `throw error;`
    Throw(Expr),
    /// `try { body } catch (e) { handler }`. `binding` is the name of the caught
    /// error in Rust, if it is named.
    Try {
        body: Vec<Stmt>,
        binding: Option<String>,
        handler: Vec<Stmt>,
    },
    /// `try { ... } finally { finalizer }`: the `finalizer` runs however the `body`
    /// is left, including by a `return` in it.
    Finally {
        body: Vec<Stmt>,
        finalizer: Vec<Stmt>,
    },
}
