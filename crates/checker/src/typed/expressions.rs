//! What an expression can be.

use crate::typed::ArrayMethod;
use crate::typed::Arrow;
use crate::typed::BinaryOp;
use crate::typed::CollectionMethod;
use crate::typed::ConsoleMethod;
use crate::typed::DomOp;
use crate::typed::Expr;
use crate::typed::ListMethod;
use crate::typed::MathFn;
use crate::typed::NumberFn;
use crate::typed::ObjectPart;
use crate::typed::Stmt;
use crate::typed::StringMethod;
use crate::typed::Type;
use crate::typed::UnaryOp;

#[derive(Debug, Clone)]
pub enum ExprKind {
    /// A literal of type `number`.
    Number(f64),
    /// A literal of type `i32`.
    Integer(i32),
    Boolean(bool),
    Variable(String),
    /// A `for` counter kept as an integer. As a value it is a `number`.
    Counter(String),
    /// Does a value that is no `boolean` count as true, as JavaScript has it?
    Truthy(Box<Expr>),
    /// `value!`: what is inside, or the program stops.
    Present(Box<Expr>),
    /// `Color[value]`: the name of the member of a numeric enum that has this value.
    /// `always` is set where `value` is itself a member, so there is a name.
    EnumName {
        name: String,
        index: Box<Expr>,
        always: bool,
    },
    /// `new Error(message)`, or `RangeError` or `TypeError`: `class` is its name.
    NewError {
        class: String,
        message: Box<Expr>,
    },
    /// An object of a class that extends `Error`, as the `Error` that holds it.
    ErrorFrom(Box<Expr>),
    /// `error.name` or `error.message`.
    ErrorPart {
        error: Box<Expr>,
        name: bool,
    },
    /// `error instanceof class`
    InstanceOf {
        value: Box<Expr>,
        class: String,
    },
    /// `value instanceof Class`, where `value` is an interface or a base class
    /// and `class` is a class that is one.
    IsInstance {
        value: Box<Expr>,
        class: String,
    },
    /// A value of an interface or base class, after a check has shown that it is
    /// the class that the whole expression's type names.
    Downcast(Box<Expr>),
    /// `new WeakRef(value)`
    NewWeak(Box<Expr>),
    /// `/pattern/flags` or `new RegExp(pattern, flags)`
    NewRegExp {
        pattern: Box<Expr>,
        flags: Option<Box<Expr>>,
    },
    /// `i++`, `a = b` and the like used as a value: the `effect` is done, and the value
    /// is what `read` gives, before the effect if `before`, and after it if not.
    Effect {
        effect: Box<Stmt>,
        read: Box<Expr>,
        before: bool,
    },
    /// `new Date()`, or with milliseconds (a `number`) or a text.
    NewDate(Option<Box<Expr>>),
    /// `Date.now()`
    DateNow,
    /// A getter of a date: `name` is the method of JavaScript, which gives a
    /// `number`, or a text for `toISOString`.
    /// `Date.UTC(...)` or `Date.parse(text)`: a time, in milliseconds.
    DateStatic {
        name: String,
        args: Vec<Expr>,
    },
    /// `new Date(year, month, ...)`, in the local time zone.
    NewDateParts(Vec<Expr>),
    /// `date.setHours(h, m)` and the like: changes the date, and gives the new time.
    DateSet {
        date: Box<Expr>,
        name: String,
        args: Vec<Expr>,
    },
    /// A getter, or a method that gives text (`toLocaleDateString("en-US")`, whose
    /// locale is the argument).
    DateGet {
        date: Box<Expr>,
        name: String,
        args: Vec<Expr>,
    },
    /// `regexp.test(text)`
    /// `regexp.source`, `regexp.global`, `regexp.lastIndex` and the like.
    RegExpProperty {
        regexp: Box<Expr>,
        name: String,
    },
    /// `regexp.lastIndex = value;`, which gives nothing.
    RegExpSetLastIndex {
        regexp: Box<Expr>,
        value: Box<Expr>,
    },
    RegExpTest {
        regexp: Box<Expr>,
        text: Box<Expr>,
    },
    /// `weak.deref()`: the target if something still holds it.
    DerefWeak(Box<Expr>),
    /// `left || right` as a value. If `left` counts as true, the value is
    /// `kept`, which reads it as the variable `__left`.
    Or {
        left: Box<Expr>,
        kept: Box<Expr>,
        right: Box<Expr>,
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
    /// `[a, b]` where a tuple is wanted.
    TupleLiteral(Vec<Expr>),
    /// `tuple[0]`: the item `at` of a tuple.
    TupleItem {
        object: Box<Expr>,
        at: usize,
    },
    /// `array[index]`
    ElementAt {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    /// `array.push(value)`, or `array.push(a, ...b)` where `value` is the list
    /// of what is added.
    Push {
        object: Box<Expr>,
        value: Box<Expr>,
        many: bool,
    },
    /// `array.pop()`
    Pop(Box<Expr>),
    /// `a.shift()`
    Shift(Box<Expr>),
    /// `a.unshift(value)`, with `many` as for `Push`.
    Unshift {
        object: Box<Expr>,
        value: Box<Expr>,
        many: bool,
    },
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
        /// The callback asks for the array itself, after the index.
        with_array: bool,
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
    /// An object of a class seen as an interface it implements.
    Upcast(Box<Expr>),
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
    /// `value === null` where the value is a `T | null | undefined`: it is
    /// there, and empty. `IsNull` asks for `undefined` there.
    IsNullValue {
        value: Box<Expr>,
        negated: bool,
    },
    /// `left ?? right`. `right` is evaluated only if `left` is null.
    Coalesce {
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// `condition ? then_value : else_value`. Only one of the values is
    /// evaluated.
    Conditional {
        condition: Box<Expr>,
        then_value: Box<Expr>,
        else_value: Box<Expr>,
    },
    /// A function or constant of `Math`, or `**`. The type of the whole says
    /// whether `abs`, `min` and `max` work on `i32` or `number`.
    Math {
        func: MathFn,
        args: Vec<Expr>,
    },
    /// `Number(...)`, `parseInt(...)`, `toFixed(...)` and the like.
    NumberOp {
        func: NumberFn,
        args: Vec<Expr>,
    },
    /// A variable declared at the top of the file.
    Global(String),
    /// `object?.rest`: nothing if the object is `null`, and otherwise `body`, in
    /// which the variable `name` holds the object.
    Optional {
        object: Box<Expr>,
        name: String,
        body: Box<Expr>,
    },
    /// `new Map()`, or `new Set(items)` with the array in `args`.
    NewCollection(Vec<Expr>),
    /// A method or `size` of a map or a set.
    CollectionCall {
        object: Box<Expr>,
        method: CollectionMethod,
        args: Vec<Expr>,
    },
    /// An optional property that an object literal leaves out.
    Absent,
    /// `...value` among the items of an array literal.
    Spread(Box<Expr>),
    /// An object literal with a `...` in it.
    SpreadObject {
        name: String,
        parts: Vec<ObjectPart>,
        /// The names and types of the type's properties.
        fields: Vec<(String, Type)>,
    },
    /// `console.log(...)` and its other methods.
    Console {
        method: ConsoleMethod,
        args: Vec<Expr>,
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
    /// An array method without a callback. Only the optional arguments that
    /// were written are listed.
    ListCall {
        object: Box<Expr>,
        method: ListMethod,
        args: Vec<Expr>,
    },
    /// Any other method of a string. Only the optional arguments that were
    /// written are listed.
    StringCall {
        object: Box<Expr>,
        method: StringMethod,
        args: Vec<Expr>,
    },
    /// `s.slice(start, end)`
    Slice {
        object: Box<Expr>,
        start: Option<Box<Expr>>,
        end: Option<Box<Expr>>,
    },
}
