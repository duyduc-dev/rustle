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

    /// `T extends X` on a class or interface: a copy made for some types must
    /// have types that fit. A copy that does not is not checked further. The
    /// error is placed at the declaration, because a copy does not remember
    /// where it was asked for.
    pub(crate) fn bounds_hold(&mut self, copy: &str) -> bool {
        let Some((base, args)) = self.generic_types.made_from(copy) else {
            return true;
        };
        let args = args.to_vec();
        let Some(declaration) = self.generic_types.declaration(base) else {
            return true;
        };
        let (pos, callee) = (declaration.pos, declaration.name.clone());
        let mut failures = Vec::new();
        for (name, bound) in declaration.bounds.clone() {
            let Some(index) = declaration.type_params.iter().position(|p| *p == name) else {
                continue;
            };
            let Some(arg) = args.get(index) else { continue };
            if !self.satisfies(arg, &bound) {
                failures.push(format!(
                    "type argument `{}` for `{name}` of `{callee}` does not satisfy `{}`",
                    type_name(arg),
                    type_name(&bound)
                ));
            }
        }
        for message in &failures {
            self.fail::<()>(pos, message.clone());
        }
        failures.is_empty()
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
