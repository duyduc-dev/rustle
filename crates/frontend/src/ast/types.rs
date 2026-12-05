//! Types as written in source.

/// A result of `typeof` that can be checked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TypeTag {
    Number,
    String,
    Boolean,
}

/// What may be done through an array's type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Access {
    /// `T[]`
    Full,
    /// `readonly T[]`, which has no method or assignment that changes the array.
    ReadOnly,
}

/// What a value may be instead of one of its type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Nothing {
    Null,
    Undefined,
    /// `T | null | undefined`: stored as an `Option` of an `Option`, where the
    /// outer `None` is `undefined` and `Some(None)` is `null`.
    Both,
}

impl Nothing {
    /// How it is written in source.
    pub fn word(self) -> &'static str {
        match self {
            Nothing::Null => "null",
            Nothing::Undefined => "undefined",
            Nothing::Both => "null | undefined",
        }
    }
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
    /// One of a few strings, such as `"off" | "on"`: sorted, and each once. In
    /// Rust it is any other string.
    Text(Vec<String>),
    /// `T[]` or `readonly T[]`, holding `T`. Both are the same array in Rust.
    Array(Box<Type>, Access),
    /// `[A, B]`: two to four items, each of its own type. A handle to the items, as
    /// an array is, so that a second name sees a change.
    Tuple(Vec<Type>),
    /// A type parameter of a generic function, such as `T`. Only the generic
    /// function itself has these: each copy made for a call has concrete types.
    Param(String),
    /// `Box<number>`: a generic class or interface with its type arguments. It
    /// is only there until the program is rewritten (`Generics`), which turns
    /// each into an `Object` named for its arguments.
    Applied(String, Vec<Type>),
    /// An interface or class, by name.
    Object(String),
    /// `T | null` or `T | undefined`, holding `T`. Both are an `Option` in Rust,
    /// and the checker keeps them apart.
    Nullable(Box<Type>, Nothing),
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
    /// `SubmitEvent`, what a `submit` listener receives.
    SubmitEvent,
    /// `DOMRect`, what `getBoundingClientRect()` gives: a copy of the moment.
    Rect,
    /// `Map<K, V>`
    Map(Box<Type>, Box<Type>),
    /// `Record<string, V>` or `Record<number, V>`: an object used as a dictionary.
    /// Its keys are text either way; a number is turned into its JS text.
    Record(Box<Type>, RecordKey),
    /// `WeakRef<T>`: a pointer that does not keep its target alive. `T` is an
    /// object or an element.
    WeakRef(Box<Type>),
    /// `Error`, `RangeError` and `TypeError`: an error that can be thrown.
    Error,
    /// `RegExp`: the host's own regular expression, shared by reference.
    RegExp,
    /// `Date`: the host's own, shared by reference.
    Date,
    /// An `enum`, by its name in the program: numbers, or texts, that have names.
    Enum(String),
    /// `Set<T>`
    Set(Box<Type>),
    /// Only valid as a return type.
    Void,
    /// Only valid as a return type: the function never returns, it always
    /// throws. A call of it fits wherever a value of any type is wanted.
    Never,
}

impl Type {
    /// A `string`, or one of a few strings.
    pub fn is_string(&self) -> bool {
        matches!(self, Type::String | Type::Text(_))
    }
}

impl Type {
    /// Does a type parameter appear anywhere in it?
    pub fn has_param(&self) -> bool {
        let mut found = false;
        crate::ast::retype::map_type(self, &mut |part| {
            found |= matches!(part, Type::Param(_));
            part
        });
        found
    }

    /// A `T | undefined`.
    pub fn is_undefinable(&self) -> bool {
        matches!(self, Type::Nullable(_, Nothing::Undefined | Nothing::Both))
    }
}

/// What a `Record` is written with as its key: `K` of `{ [P in K]: V }`. JavaScript
/// keeps every key as text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RecordKey {
    /// `string`, or `string | number`: any text, and any number turned into text.
    String,
    /// `number`: any number, kept as its text.
    Number,
    /// A union of texts, `"red" | "green"`: exactly these keys, all there. Sorted.
    Fixed(Vec<String>),
    /// An enum, by its name in the program: one key for the value of each member.
    Enum(String),
}

impl RecordKey {
    /// How the key is written in a type.
    pub fn describe(&self) -> String {
        match self {
            RecordKey::String => "string".to_string(),
            RecordKey::Number => "number".to_string(),
            RecordKey::Enum(name) => name.clone(),
            RecordKey::Fixed(keys) => keys
                .iter()
                .map(|key| format!("\"{key}\""))
                .collect::<Vec<_>>()
                .join(" | "),
        }
    }
}
