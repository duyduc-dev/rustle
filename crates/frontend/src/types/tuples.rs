//! Tuple types: `[number, string]`.

use crate::ast::Type;
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, TSTupleElement};

/// The most items a tuple has: the runtime has a type for each size.
const LARGEST: usize = 4;

impl Lowerer {
    pub(crate) fn tuple_type(&self, tuple: &js::TSTupleType) -> Lowered<Type> {
        let mut items = Vec::new();
        for element in &tuple.element_types {
            let ty = match element {
                TSTupleElement::TSOptionalType(optional) => {
                    let message = "an optional item in a tuple is not supported";
                    return Err(self.error(optional.span, message));
                }
                TSTupleElement::TSRestType(rest) => {
                    let message = "a `...` item in a tuple is not supported";
                    return Err(self.error(rest.span, message));
                }
                TSTupleElement::TSNamedTupleMember(member) => {
                    let message = "a named item in a tuple is not supported";
                    return Err(self.error(member.span, message));
                }
                other => other.to_ts_type(),
            };
            items.push(self.held_type(ty)?);
        }
        if !(2..=LARGEST).contains(&items.len()) {
            return Err(self
                .error(tuple.span, format!("a tuple has 2 to {LARGEST} items"))
                .with_help("declare an interface for more, or use an array"));
        }
        Ok(Type::Tuple(items))
    }
}
