//! What the cycle collector needs of each object type: which objects it holds,
//! and how to let go of them. See `rt-core/src/gc.rs`.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::recursion::objects_inside;
use tsrs_checker::typed::{Field, Type, TypeDecl};

/// Can a field of this type be emptied by `Field::clear`?
fn can_be_emptied(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Nullable(..) | Type::Array(..) | Type::Map(..) | Type::Set(_) | Type::Record(..)
    )
}

impl Generator {
    /// Does a value of this type hold objects that the collector walks?
    pub(crate) fn holds_traced(&self, ty: &Type) -> bool {
        objects_inside(ty)
            .into_iter()
            .any(|name| self.traced_types.contains(name))
    }

    /// `Trace` for a type that can reach objects in a cycle, and `Collect` for one
    /// that can be in one.
    pub(crate) fn collector_implementations(&mut self, declaration: &TypeDecl) {
        let owner = &declaration.name;
        if !self.traced_types.contains(owner) {
            return;
        }
        let name = rust_name(owner);
        let traced: Vec<&Field> = declaration
            .fields
            .iter()
            .filter(|field| self.holds_traced(&field.ty))
            .collect();
        self.line("");
        self.line(&format!("impl __rt::Trace for {name} {{"));
        self.depth += 1;
        self.line("fn trace(&self, visit: &mut dyn __rt::Visit) {");
        self.depth += 1;
        for field in &traced {
            self.line(&format!(
                "__rt::Trace::trace(&self.{}, visit);",
                rust_name(&field.name)
            ));
        }
        self.depth -= 1;
        self.line("}");
        self.depth -= 1;
        self.line("}");
        if !self.gc_types.contains(owner) {
            return;
        }
        self.line("");
        self.line(&format!("impl __rt::Collect for {name} {{"));
        self.depth += 1;
        self.line("fn slot(&self) -> &__rt::Slot {");
        self.line("    &self.__slot");
        self.line("}");
        self.line("");
        self.line("fn clear(&self) {");
        self.depth += 1;
        for field in traced.iter().filter(|field| can_be_emptied(&field.ty)) {
            // A field kept as a plain `Field` can be emptied; a `Chained` one
            // keeps what it holds.
            if self.field_cell(owner, &field.ty) == "Field" {
                self.line(&format!("self.{}.clear();", rust_name(&field.name)));
            }
        }
        self.depth -= 1;
        self.line("}");
        self.depth -= 1;
        self.line("}");
    }
}
