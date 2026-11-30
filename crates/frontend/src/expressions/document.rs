//! The browser's `document`.

use crate::lower::Lowerer;
use oxc_ast::ast::Expression;

impl Lowerer {
    /// Gives `Math.floor` a clearer message than "cannot find name `Math`".
    /// Is this the browser's `document`, not something of the same name that the
    /// file declares?
    pub(crate) fn is_document(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "document"
                && self.find("document").is_none()
                && !self.function_names.contains("document"))
    }
}
