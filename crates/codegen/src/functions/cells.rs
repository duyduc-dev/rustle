//! Shared variables, which live in cells.

use crate::generator::Generator;
use crate::needs::Need;
use crate::types::is_copy;
use tsrs_checker::typed::Type;

impl Generator {
    /// The type of a shared variable, and the kind of cell inside it.
    pub(crate) fn cell(&mut self, ty: &Type) -> (String, &'static str) {
        self.need(Need::Rc);
        let cell = self.cell_kind(ty);
        (format!("Rc<{cell}<{}>>", self.type_text(ty)), cell)
    }

    /// `Cell` for values Rust copies, the runtime's `Field` for the others.
    pub(crate) fn cell_kind(&mut self, ty: &Type) -> &'static str {
        if is_copy(ty) {
            self.need(Need::Cell);
            "Cell"
        } else {
            self.need(Need::Field);
            "Field"
        }
    }
}
