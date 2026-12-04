//! `readonly` arrays: what may be used as one, and what they do not allow.

use crate::state::Checker;
use crate::type_name::type_name;
use tsrs_frontend::ast::{Access, Pos, Type};

/// The methods of arrays that change the array they are called on.
const CHANGING: [&str; 8] = [
    "push", "pop", "shift", "unshift", "sort", "reverse", "splice", "fill",
];

const COPY_HELP: &str = "change a copy instead: `const copy: number[] = values.slice();`";

/// Is `from` an array, perhaps one that may be missing, that can be used as the
/// `readonly` one `to`? In Rust they are the same. The items must be of the same
/// type: otherwise one name for the array could put into it what another does
/// not expect.
pub(crate) fn is_readonly_view(from: &Type, to: &Type) -> bool {
    match (from, to) {
        (Type::Array(from, _), Type::Array(to, Access::ReadOnly)) => from == to,
        (Type::Nullable(from, one), Type::Nullable(to, other)) => {
            one == other && is_readonly_view(from, to)
        }
        _ => false,
    }
}

/// The type of a new array made from one of type `ty`, which can be changed
/// whatever the first one allows.
pub(crate) fn changeable(ty: &Type) -> Type {
    match ty {
        Type::Array(item, _) => Type::Array(item.clone(), Access::Full),
        other => other.clone(),
    }
}

impl Checker {
    /// Reports a method that would change a `readonly` array. `None` if it did.
    pub(crate) fn allows_method(&mut self, pos: Pos, array: &Type, name: &str) -> Option<()> {
        let read_only = matches!(array, Type::Array(_, Access::ReadOnly));
        if !read_only || !CHANGING.contains(&name) {
            return Some(());
        }
        let found = type_name(array);
        let message = format!("`{name}` changes the array, which a `{found}` does not allow");
        self.fail_with_help(pos, message, COPY_HELP)
    }

    /// Reports an assignment to an item of a `readonly` array.
    pub(crate) fn cannot_assign_item<T>(&mut self, pos: Pos, array: &Type) -> Option<T> {
        let found = type_name(array);
        let message = format!("cannot assign to an item of a `{found}`");
        self.fail_with_help(pos, message, COPY_HELP)
    }
}
