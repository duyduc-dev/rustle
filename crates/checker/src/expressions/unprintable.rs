//! What printing a value cannot show.

use crate::state::Checker;
use tsrs_frontend::ast::Type;

impl Checker {
    /// What printing a value of this type would reach that the console cannot
    /// show: a `WeakRef` has no target to show.
    pub(crate) fn unprintable(&self, ty: &Type, seen: &mut Vec<String>) -> Option<&'static str> {
        match ty {
            Type::WeakRef(_) => Some("WeakRef"),
            Type::Error => Some("Error"),
            Type::RegExp => Some("RegExp"),
            Type::Date => Some("Date"),
            Type::Array(inner, _) | Type::Nullable(inner, _) | Type::Set(inner) => {
                self.unprintable(inner, seen)
            }
            Type::Map(key, value) => self
                .unprintable(key, seen)
                .or_else(|| self.unprintable(value, seen)),
            Type::Union(members) => members.iter().find_map(|m| self.unprintable(m, seen)),
            Type::Object(name) => self.object_unprintable(name, seen),
            Type::Tagged(names) => names
                .iter()
                .find_map(|name| self.object_unprintable(name, seen)),
            _ => None,
        }
    }

    fn object_unprintable(&self, name: &str, seen: &mut Vec<String>) -> Option<&'static str> {
        if seen.iter().any(|done| done == name) {
            return None;
        }
        seen.push(name.to_string());
        if self.is_trait(name) {
            return Some("interface");
        }
        let fields = &self.types[name].fields;
        fields
            .iter()
            .find_map(|field| self.unprintable(&field.ty, seen))
    }
}
