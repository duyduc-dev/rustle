//! Using a variable as a value.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::types::is_copy;
use tsrs_checker::typed::Type;

impl Generator {
    /// Using one of these by value would move it away, so the new owner gets a
    /// clone. That copies only a handle.
    pub(crate) fn variable_value(&mut self, name: &str, ty: &Type) -> String {
        match ty {
            Type::String
            | Type::Text(_)
            | Type::Array(..)
            | Type::Tuple(_)
            | Type::Map(..)
            | Type::Record(..)
            | Type::WeakRef(_)
            | Type::RegExp
            | Type::Date
            | Type::Set(_)
            | Type::Element
            | Type::Input
            | Type::KeyboardEvent
            | Type::Rect
            | Type::SubmitEvent => format!("{}.clone()", rust_name(name)),
            // A text enum is a `Str`; a numeric one is an `i32`.
            Type::Enum(of) if self.enums.get(of).is_some_and(|declared| declared.text) => {
                format!("{}.clone()", rust_name(name))
            }
            Type::Union(_) | Type::Tagged(_) if !is_copy(ty) => {
                format!("{}.clone()", rust_name(name))
            }
            Type::Nullable(inner, _) if !is_copy(inner) => {
                format!("{}.clone()", rust_name(name))
            }
            // Written this way so that a method named `clone` in your code
            // cannot be confused with copying the handle.
            Type::Object(_) | Type::Function { .. } => {
                self.need(Need::Rc);
                format!("Rc::clone(&{})", rust_name(name))
            }
            _ => rust_name(name),
        }
    }
}
