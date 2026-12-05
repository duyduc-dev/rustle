//! The browser's `document` and timers.

use crate::ast::DomOp;
use crate::lower::Lowerer;
use oxc_ast::ast::Expression;

impl Lowerer {
    /// Is this the browser's `document`, not something of the same name that the
    /// file declares?
    pub(crate) fn is_document(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "document"
                && self.find("document").is_none()
                && !self.has_value("document"))
    }

    /// Is this the browser's `window` (or `globalThis`), not something of the same
    /// name that the file declares?
    pub(crate) fn is_window(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if (id.name == "window" || id.name == "globalThis")
                && self.find(id.name.as_str()).is_none()
                && !self.has_value(id.name.as_str()))
    }

    /// The timer function of this name, unless the file declares its own.
    pub(crate) fn timer(&self, name: &str) -> Option<DomOp> {
        if self.has_value(name) {
            return None;
        }
        Some(match name {
            "setTimeout" => DomOp::SetTimer { repeats: false },
            "setInterval" => DomOp::SetTimer { repeats: true },
            "clearTimeout" => DomOp::ClearTimer { repeats: false },
            "clearInterval" => DomOp::ClearTimer { repeats: true },
            _ => return None,
        })
    }
}
