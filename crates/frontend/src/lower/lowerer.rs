//! The state of lowering, and reporting errors.

use crate::ast::BindingId;
use crate::ast::Function;
use crate::ast::Pos;
use crate::ast::Renamed;
use crate::ast::Stmt;
use crate::ast::Type;
use crate::ast::TypeDecl;
use crate::ast::TypeKind;
use crate::diagnostic::Diagnostic;
use crate::lower::BUILTINS;
use crate::lower::DeclaredConst;
use crate::lower::Static;
use crate::scope::FileScope;
use oxc_span::Span;
use std::collections::{HashMap, HashSet};

// `Result<T, E>` is either `Ok(T)` or `Err(E)`. The `?` operator used below
// returns early on `Err`, much like an exception propagating, but visibly.
pub(crate) type Lowered<T> = Result<T, Diagnostic>;

#[derive(Clone, Copy)]
pub(crate) struct Binding {
    pub(crate) id: BindingId,
    pub(crate) is_const: bool,
    /// False between the start of a block and the line that declares the name.
    pub(crate) initialized: bool,
}

/// A method that an abstract class declares and its subclasses must write.
#[derive(Clone)]
pub(crate) struct AbstractMember {
    /// The class that declares it, by its name in the program.
    pub(crate) origin: String,
    /// Its signature, with no body.
    pub(crate) method: crate::ast::Method,
}

/// A property that an abstract class declares and its subclasses must have.
#[derive(Clone)]
pub(crate) struct AbstractField {
    /// The class that declares it, by its name in the program.
    pub(crate) origin: String,
    pub(crate) field: crate::ast::Field,
}

/// What a class declares `abstract`.
#[derive(Clone, Default)]
pub(crate) struct AbstractDeclared {
    pub(crate) methods: Vec<AbstractMember>,
    pub(crate) fields: Vec<AbstractField>,
}

pub(crate) struct Lowerer {
    /// What each file knows about the names at the top level.
    pub(crate) files: Vec<FileScope>,
    /// The file being lowered.
    pub(crate) current: usize,
    /// The file being built.
    pub(crate) entry: usize,
    /// The names at the top level that some file has declared, as written.
    pub(crate) taken: HashSet<String>,
    /// The declarations given another name, since their own was taken.
    pub(crate) renamed: Renamed,
    /// The functions that some file imports under another name.
    pub(crate) aliased: HashSet<String>,
    pub(crate) function_names: HashSet<String>,
    /// Those of them that have type parameters.
    pub(crate) generic_functions: HashSet<String>,
    /// Functions that write `x is T` as their result.
    pub(crate) guard_functions: HashSet<String>,
    /// The type parameters of the function being lowered, such as `T`.
    pub(crate) type_params: Vec<String>,
    /// The functions declared as a `const`.
    pub(crate) const_functions: HashMap<String, DeclaredConst>,
    /// Those that code inside a function, other than their own, uses.
    pub(crate) used_by_others: HashSet<String>,
    /// The one being lowered.
    pub(crate) in_const_function: Option<String>,
    /// Set when the initial value being lowered calls something.
    pub(crate) initializer_calls: bool,
    /// The variables at the top of a file, by name.
    pub(crate) globals: HashMap<String, GlobalName>,
    /// Their types, known once their initializers are being lowered.
    pub(crate) global_types: HashMap<String, Type>,
    /// While lowering what follows a `?.`: the part before it, and the variable
    /// that stands for it.
    pub(crate) substitutes: Vec<(Span, BindingId)>,
    /// Set while lowering the initializers.
    pub(crate) in_initializer: bool,
    /// `let a = null;` with no type: the type found from what is assigned later,
    /// by the file and the place of the declarator.
    pub(crate) null_starts: HashMap<(usize, u32), Type>,
    /// `export const a = 5;` in the file being built: the written name, its type
    /// and where it is.
    pub(crate) value_exports: Vec<(String, Type, Pos)>,
    /// The local copies of top-level constants that the function being lowered
    /// begins with.
    pub(crate) copies: Vec<Stmt>,
    /// The functions made for default values of parameters.
    pub(crate) default_functions: Vec<Function>,
    /// The interfaces and classes of the program.
    pub(crate) types: HashMap<String, TypeKind>,
    /// The class each class extends, by names in the program.
    pub(crate) superclass: HashMap<String, String>,
    /// The classes that others extend. Each is an interface, with a class of the
    /// same name behind `__`.
    pub(crate) bases: HashSet<String>,
    /// The abstract classes, by their names in the program. Each is also in `bases`.
    pub(crate) abstract_classes: HashSet<String>,
    /// What an abstract class (or one that extends it) still leaves to its
    /// subclasses, by the class's name in the program.
    pub(crate) abstract_members: HashMap<String, AbstractDeclared>,
    /// Classes that are only copied from and never made: the `__A` behind an
    /// abstract class `A`.
    pub(crate) hidden_classes: HashSet<String>,
    /// Lowering an `abstract` method, which has no body.
    pub(crate) lowering_abstract: bool,
    /// The classes lowered so far, with what they get from their base, by their
    /// name in the program: those that extend them copy from here.
    pub(crate) lowered_classes: HashMap<String, TypeDecl>,
    /// The methods written `(): this`, by class and name: a class that inherits one
    /// gets itself back from it.
    pub(crate) this_methods: HashSet<(String, String)>,
    /// Every interface a class implements, written on it or on a base.
    pub(crate) class_interfaces: HashMap<String, Vec<String>>,
    /// How many variables the constructor of a class uses, with those it gets
    /// from its base's constructor.
    pub(crate) ctor_ids: HashMap<String, usize>,
    /// Declarations made along with the one being lowered.
    pub(crate) extra_types: Vec<TypeDecl>,
    /// The base of the class being lowered, and what it calls through `super`.
    pub(crate) base_of_current: Option<String>,
    pub(crate) super_calls: Vec<String>,
    /// Each class that extends `Error`, `RangeError` or `TypeError`, with which.
    pub(crate) error_classes: HashMap<String, String>,
    /// Set until the first statement of a subclass constructor is lowered, which
    /// is where `super(...)` belongs; and whether it was there.
    pub(crate) super_first: bool,
    pub(crate) super_done: bool,
    /// The number the first variable of the function being lowered gets.
    pub(crate) first_id: BindingId,
    /// The `static` members, by class and member.
    pub(crate) statics: HashMap<(String, String), Static>,
    /// The class whose members are being lowered, for what is `private`.
    pub(crate) current_class: Option<String>,
    /// Set while lowering a `static` member, which has no `this`.
    pub(crate) in_static: bool,
    /// Set inside a method of an object literal, where `this` is refused.
    pub(crate) in_literal_method: bool,
    /// Whether `this` means something here.
    pub(crate) in_class: bool,
    /// Innermost scope last.
    pub(crate) scopes: Vec<HashMap<String, Binding>>,
    pub(crate) next_id: BindingId,
    pub(crate) reassigned: HashSet<BindingId>,
    pub(crate) loop_depth: usize,
    /// The labels of the loops around the statement, with how deep each loop is.
    pub(crate) labels: Vec<(String, usize)>,
    /// For each `try` body being lowered: the loop and `switch` depths where it
    /// begins. A `break` or `continue` there cannot leave it.
    pub(crate) try_bases: Vec<(usize, usize)>,
    /// How many `switch` statements surround the code, inside the innermost
    /// function.
    pub(crate) switch_depth: usize,
    pub(crate) switch_count: usize,
    /// The `kind` of each object type that declares one.
    pub(crate) tags: HashMap<String, String>,
    /// For each of those, the property that holds the tag.
    pub(crate) tag_fields: HashMap<String, String>,
    /// The types whose tag is `true` or `false`.
    pub(crate) tag_booleans: HashSet<String>,
    /// The object types written inline, by their text without spaces, and the
    /// name each has in the program.
    pub(crate) inline_shapes: HashMap<String, String>,
    /// The inline types not lowered yet, and those that are.
    pub(crate) inline_to_define: Vec<String>,
    pub(crate) inline_types: Vec<TypeDecl>,
    /// The type parameters of the inline types that name any, such as `__Obj1<T>`.
    pub(crate) inline_generic: HashMap<String, Vec<String>>,
    /// `Partial<T>` and the like, by where they are written, and waiting for members.
    pub(crate) derived_names: HashMap<String, String>,
    pub(crate) derived: Vec<crate::types::Derived>,
    /// The names `keyof` gives, by the type's name in the program.
    pub(crate) key_names: HashMap<String, crate::types::KeyNames>,
    /// `type` names not worked out yet.
    pub(crate) pending_aliases: HashSet<String>,
    /// The generic classes and interfaces, by name in the program, with how many
    /// type parameters each has.
    pub(crate) generic_types: HashMap<String, usize>,
    /// For a generic class, interface or `type` with defaults (`<T = number>`):
    /// the default of each type parameter, if it has one.
    pub(crate) generic_defaults: HashMap<String, Vec<Option<Type>>>,
    /// The generic `type` names that only name another type: their type
    /// parameters and what they stand for, with those in it.
    pub(crate) generic_aliases: HashMap<String, (Vec<String>, Type)>,
    /// `interface C extends B<number>`: the types written after the parent, by
    /// the names of the child and of the parent.
    pub(crate) parent_args: HashMap<(String, String), Vec<Type>>,
    /// What each other `type` name stands for.
    pub(crate) aliases: HashMap<String, Type>,
    pub(crate) union_names: Vec<(String, Vec<String>)>,
    /// The enums, in the order declared.
    pub(crate) enums: Vec<crate::ast::EnumDecl>,
    /// Set when a type could not be lowered only because it uses a pending name.
    pub(crate) waiting: std::cell::Cell<bool>,
    /// The arrow functions being lowered, innermost last.
    pub(crate) closures: Vec<Closure>,
    pub(crate) captured: HashSet<BindingId>,
    pub(crate) assigned_by_closures: HashSet<BindingId>,
    pub(crate) arrow_count: usize,
    /// Local functions that are only ever called (see `Arrow::weak_self`).
    pub(crate) weak_locals: HashSet<BindingId>,
    /// Set once the page is mentioned. A `Cell` can be changed through `&self`,
    /// which lowering a type has.
    pub(crate) uses_dom: std::cell::Cell<bool>,
}

/// A variable at the top of the file.
#[derive(Clone, Copy)]
pub(crate) struct GlobalName {
    pub(crate) constant: bool,
    /// Whether its first value has been given, at this point of the
    /// initializers. Inside functions every one has.
    pub(crate) ready: bool,
}

/// What is being learned about one arrow function.
pub(crate) struct Closure {
    /// Scopes from this position on belong to the arrow function.
    pub(crate) first_scope: usize,
    pub(crate) captures: Vec<(BindingId, String)>,
    pub(crate) uses_this: bool,
}

impl Lowerer {
    pub(crate) fn error(&self, span: Span, message: impl Into<String>) -> Diagnostic {
        let positions = &self.file().positions;
        positions.diagnostic(span.start as usize, message)
    }

    pub(crate) fn position(&self, span: Span) -> Pos {
        self.file().positions.position(span.start as usize)
    }

    pub(crate) fn check_name(&self, name: &str, span: Span) -> Lowered<()> {
        let ascii = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !ascii {
            return Err(self.error(
                span,
                format!("`{name}`: names may only use ASCII letters, digits and `_`"),
            ));
        }
        if name.starts_with("__") {
            return Err(self.error(span, format!("`{name}` is a reserved name")));
        }
        if BUILTINS.contains(&name) {
            return Err(self.error(span, format!("`{name}` is a built-in function")));
        }
        Ok(())
    }
}
