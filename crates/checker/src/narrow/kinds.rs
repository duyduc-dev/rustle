//! The kinds of value a variable may hold.

use std::collections::{BTreeSet, HashMap};
use tsrs_frontend::ast::{BindingId, Nothing, Type, TypeTag};

/// One kind of value, as `typeof`, a null check and a `kind` property tell them
/// apart.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    /// `null`. Also what a `T | undefined` is when it is nothing: a type that
    /// has only one of the two needs no telling apart.
    Null,
    /// `undefined`, in a type that may be both.
    Undefined,
    Number,
    String,
    Boolean,
    /// A string that a check has shown to be this text. Only a variable declared
    /// as `string` holds these: `t === "a"` leaves `{Text("a")}`.
    Text(String),
    /// An object of this type.
    Object(String),
    /// A value of an interface or base class that a check has shown to be this
    /// class (`x instanceof Class`).
    Instance(String),
    /// Arrays and functions.
    Other,
}

pub(crate) type Kinds = BTreeSet<Kind>;

/// For each variable listed, the kinds it can still hold. One that is not listed
/// may hold anything its type allows.
pub(crate) type Narrowed = HashMap<BindingId, Kinds>;

/// Every kind a value of this type can be.
pub(crate) fn kinds_of(ty: &Type) -> Kinds {
    let kind = match ty {
        Type::Number | Type::I32 => Kind::Number,
        Type::String | Type::Text(_) => Kind::String,
        Type::Boolean => Kind::Boolean,
        Type::Object(name) => Kind::Object(name.clone()),
        Type::Union(members) => return members.iter().flat_map(kinds_of).collect(),
        Type::Tagged(names) => return names.iter().cloned().map(Kind::Object).collect(),
        Type::Nullable(inner, nothing) => {
            let mut kinds = kinds_of(inner);
            kinds.insert(Kind::Null);
            if *nothing == Nothing::Both {
                kinds.insert(Kind::Undefined);
            }
            return kinds;
        }
        _ => Kind::Other,
    };
    Kinds::from([kind])
}

pub(crate) fn tag_kind(tag: TypeTag) -> Kind {
    match tag {
        TypeTag::Number => Kind::Number,
        TypeTag::String => Kind::String,
        TypeTag::Boolean => Kind::Boolean,
    }
}

/// Can a check tell us more about a variable of this type?
pub(crate) fn can_narrow(ty: &Type) -> bool {
    matches!(ty, Type::Nullable(..) | Type::Union(_) | Type::Tagged(_))
}

/// The type of a variable declared as `declared` that can only hold `kinds`.
pub(crate) fn narrowed_type(declared: &Type, kinds: &Kinds) -> Type {
    let (inner, nullable) = match declared {
        Type::Nullable(inner, nothing) => (&**inner, Some(*nothing)),
        other => (other, None),
    };
    // A `T | null | undefined` that cannot hold a `T` any more: what is left of
    // the two, as a type that has only one of them.
    if nullable == Some(Nothing::Both) && kinds_of(inner).is_disjoint(kinds) {
        return match (
            kinds.contains(&Kind::Null),
            kinds.contains(&Kind::Undefined),
        ) {
            (true, false) => Type::Nullable(Box::new(inner.clone()), Nothing::Null),
            (false, true) => Type::Nullable(Box::new(inner.clone()), Nothing::Undefined),
            _ => declared.clone(),
        };
    }
    // A `string` that is one of some texts.
    if *inner == Type::String && !kinds.contains(&Kind::String) && nullable.is_none() {
        let texts: Vec<String> = kinds
            .iter()
            .filter_map(|kind| match kind {
                Kind::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect();
        if !texts.is_empty() {
            return Type::Text(texts);
        }
    }
    // An interface or base class that a check has shown to be one class of it.
    if let (Type::Object(_) | Type::Error, 1, Some(Kind::Instance(to))) =
        (inner, kinds.len(), kinds.first())
    {
        return Type::Object(to.clone());
    }
    let possible = |ty: &Type| !kinds_of(ty).is_disjoint(kinds);
    let narrowed = match inner {
        Type::Union(members) => {
            let mut kept: Vec<Type> = members.iter().filter(|m| possible(m)).cloned().collect();
            match kept.len() {
                // Only `null`, or nothing at all: leave the type alone.
                0 => return declared.clone(),
                1 => kept.remove(0),
                _ => Type::Union(kept),
            }
        }
        Type::Tagged(names) => {
            let mut kept: Vec<String> = names
                .iter()
                .filter(|name| kinds.contains(&Kind::Object((*name).clone())))
                .cloned()
                .collect();
            match kept.len() {
                0 => return declared.clone(),
                1 => Type::Object(kept.remove(0)),
                _ => Type::Tagged(kept),
            }
        }
        single if possible(single) => single.clone(),
        _ => return declared.clone(),
    };
    let nothing_of = |nothing| Type::Nullable(Box::new(narrowed.clone()), nothing);
    match nullable {
        // What is left of the two, when a type may be both.
        Some(Nothing::Both) => match (
            kinds.contains(&Kind::Null),
            kinds.contains(&Kind::Undefined),
        ) {
            (true, true) => nothing_of(Nothing::Both),
            (true, false) => nothing_of(Nothing::Null),
            (false, true) => nothing_of(Nothing::Undefined),
            (false, false) => narrowed,
        },
        // `Kind::Null` stands for `undefined` too: such a type has only one.
        Some(nothing) if kinds.contains(&Kind::Null) => nothing_of(nothing),
        _ => narrowed,
    }
}
