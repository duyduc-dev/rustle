//! `T extends X`: a type given for `T` must be something `X` accepts.
//!
//! The body of a generic function is only ever checked with the types filled in,
//! so a constraint changes nothing there (`x.name` just works when the type has
//! `name`). What it adds is the early, clear error at the call.

use super::Found;
use crate::conversions::fits;
use crate::state::Checker;
use crate::type_name::type_name;
use tsrs_frontend::ast::{Pos, Type};

impl Checker {
    pub(crate) fn check_bounds(
        &mut self,
        pos: Pos,
        callee: &str,
        bounds: &[(String, Type)],
        found: &Found,
    ) -> Option<()> {
        for (name, bound) in bounds {
            let Some(ty) = found.get(name) else {
                continue;
            };
            if !self.satisfies(ty, bound) {
                let message = format!(
                    "type argument `{}` for `{name}` of `{callee}` does not satisfy `{}`",
                    type_name(ty),
                    type_name(bound)
                );
                return self.fail(pos, message);
            }
        }
        Some(())
    }

    /// Is `ty` a `bound`? An object is one if it is that interface, implements it,
    /// or has every property and method it has, as in TypeScript.
    fn satisfies(&self, ty: &Type, bound: &Type) -> bool {
        if fits(ty, bound) {
            return true;
        }
        let (Type::Object(have), Type::Object(want)) = (ty, bound) else {
            return false;
        };
        let (Some(have_info), Some(want_info)) = (self.types.get(have), self.types.get(want))
        else {
            return false;
        };
        have_info.implements.contains(want)
            || (want_info.fields.iter().all(|f| {
                have_info
                    .fields
                    .iter()
                    .any(|g| g.name == f.name && g.ty == f.ty)
            }) && want_info.methods.iter().all(|(name, m)| {
                have_info.methods.get(name).is_some_and(|g| {
                    g.signature.params == m.signature.params
                        && g.signature.return_type == m.signature.return_type
                })
            }))
    }
}
