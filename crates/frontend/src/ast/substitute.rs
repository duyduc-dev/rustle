//! Copies of a generic function with its type parameters replaced by types.

use crate::ast::retype::{Retype, map_type};
use crate::ast::{Function, Type};
use std::collections::HashMap;

/// `function`, copied as `name`, with each type parameter replaced as `types` says.
pub fn instance(function: &Function, name: String, types: &HashMap<String, Type>) -> Function {
    let mut copy = function.clone();
    copy.name = name;
    copy.type_params.clear();
    Retype(&mut |ty| substituted(ty, types)).function(&mut copy);
    copy
}

/// `ty` with each type parameter replaced as `types` says, those that it does not
/// mention staying as they are.
pub fn substituted(ty: &Type, types: &HashMap<String, Type>) -> Type {
    map_type(ty, &mut |part| match part {
        Type::Param(name) => types.get(&name).cloned().unwrap_or(Type::Param(name)),
        other => other,
    })
}
