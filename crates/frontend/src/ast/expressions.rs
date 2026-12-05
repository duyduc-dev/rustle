//! Expressions.

use crate::ast::Arrow;
use crate::ast::BinaryOp;
use crate::ast::BindingId;
use crate::ast::ConsoleMethod;
use crate::ast::DomOp;
use crate::ast::MathFn;
use crate::ast::NumberFn;
use crate::ast::Pos;
use crate::ast::Stmt;
use crate::ast::Type;
use crate::ast::TypeTag;
use crate::ast::UnaryOp;

#[derive(Debug, Clone)]
pub struct Expr {
    pub pos: Pos,
    pub kind: ExprKind,
}

#[derive(Debug, Clone)]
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
    /// `condition ? then_value : else_value`
    Conditional {
        condition: Box<Expr>,
        then_value: Box<Expr>,
        else_value: Box<Expr>,
    },
    /// A function or constant of `Math`, or `**`.
    Math {
        func: MathFn,
        args: Vec<Expr>,
    },
    /// `Number(...)`, `parseInt(...)`, `Number.EPSILON` and the like.
    NumberOp {
        func: NumberFn,
        args: Vec<Expr>,
    },
    /// `console.log(...)` and its other methods.
    Console {
        method: ConsoleMethod,
        args: Vec<Expr>,
    },
    /// A variable declared at the top of the file.
    Global(String),
    /// `object?.rest`: `null` if the object is, and otherwise `body`, in which
    /// the variable `name` holds the object.
    Optional {
        object: Box<Expr>,
        id: BindingId,
        name: String,
        body: Box<Expr>,
    },
    /// `new Map()` or `new Set(items)`. `ty` is set where it says what it
    /// holds, as in `new Set<string>()`.
    NewCollection {
        set: bool,
        ty: Option<Type>,
        args: Vec<Expr>,
    },
    /// `undefined`
    Undefined,
    /// Whichever of the two the value compared with it may be: for `??=`, which
    /// asks for either.
    NullOrUndefined,
    /// `...value`, as an item of an array literal, or as the value of a property
    /// named `...` in an object literal.
    Spread(Box<Expr>),
    /// `this` inside a class.
    This,
    Null,
    /// `left ?? right`
    Coalesce {
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// What the name `name` of a destructuring takes: `value`, or `fallback`
    /// where that is `undefined`.
    Defaulted {
        value: Box<Expr>,
        fallback: Box<Expr>,
        name: String,
    },
    /// `value!`
    Present(Box<Expr>),
    /// `value as T`
    As {
        value: Box<Expr>,
        ty: Type,
    },
    /// `value as const`
    AsConst(Box<Expr>),
    /// `Object.freeze(value)` of an object or list written out: the fields (or
    /// items) cannot change, but what is inside them can.
    Freeze(Box<Expr>),
    /// `value satisfies T`: checked against `T`; the value keeps its own type.
    Satisfies {
        value: Box<Expr>,
        ty: Type,
    },
    /// `{ name: value, ... }`
    Object(Vec<Property>),
    /// `Object.keys(object)`, `Object.values(object)` or `Object.entries(object)`.
    ObjectView {
        object: Box<Expr>,
        view: ObjectViewKind,
    },
    /// `Color.Red`: a member of an enum, by the enum's name in the program.
    EnumMember {
        name: String,
        member: String,
    },
    /// `Color[value]`: the name of a numeric enum's member.
    EnumName {
        name: String,
        index: Box<Expr>,
    },
    /// `new Error(message)`, `new RangeError(message)` or `new TypeError(message)`.
    NewError {
        class: String,
        message: Box<Expr>,
    },
    /// `/pattern/flags`, or `new RegExp(pattern, flags)`.
    NewRegExp {
        pattern: Box<Expr>,
        flags: Option<Box<Expr>>,
    },
    /// `new Date()`, `new Date(milliseconds)` or `new Date(text)`.
    NewDate(Option<Box<Expr>>),
    /// `new Date(year, month, ...)`: two to seven numbers.
    NewDateParts(Vec<Expr>),
    /// `Date.UTC(...)` or `Date.parse(text)`.
    DateStatic {
        name: String,
        args: Vec<Expr>,
    },
    /// `Date.now()`
    DateNow,
    /// `error instanceof Error` (or `RangeError`, `TypeError`).
    InstanceOf {
        value: Box<Expr>,
        class: String,
    },
    /// `key in object`
    In {
        key: Box<Expr>,
        object: Box<Expr>,
    },
    /// `new WeakRef(value)`, or `new WeakRef<T>(value)`.
    NewWeak {
        ty: Option<Type>,
        value: Box<Expr>,
    },
    /// `new Class(args)`
    New {
        class: String,
        /// `Box<number>` of `new Box<number>(1)`; empty once the class is named for
        /// them, or for a class that is not generic.
        type_args: Vec<Type>,
        args: Vec<Expr>,
    },
    /// `i++`, `--i`, `a = b` and the like used as a value: the `effect` is done, and the
    /// value is what `read` gives before it (`i++`) or after it (the others).
    Effect {
        effect: Box<Stmt>,
        read: Box<Expr>,
        before: bool,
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
    /// A call of a generic function. `type_args` are the types written in `<...>`,
    /// all of them or none.
    GenericCall {
        callee: String,
        type_args: Vec<Type>,
        args: Vec<Expr>,
    },
    /// `object.method<number>(args)`: a method call with its types written.
    GenericMethodCall {
        object: Box<Expr>,
        method: String,
        type_args: Vec<Type>,
        args: Vec<Expr>,
    },
}

/// One entry of an object literal.
#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub pos: Pos,
    pub value: Expr,
    /// For `[key]: value`: the key, worked out when the literal runs. Only a
    /// `Record` literal may have one; the name is then empty.
    pub computed: Option<Expr>,
}

/// What `Object.keys`, `Object.values` and `Object.entries` give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectViewKind {
    Keys,
    /// The keys, as `for (const key in record)` takes them.
    InKeys,
    Values,
    Entries,
    /// `Object.fromEntries(pairs)`
    FromEntries,
}
