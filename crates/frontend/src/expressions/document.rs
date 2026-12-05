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

    /// `localStorage` (false) or `sessionStorage` (true), when it is the browser's.
    pub(crate) fn storage_area(&self, expression: &Expression) -> Option<bool> {
        let Expression::Identifier(id) = expression else {
            return None;
        };
        let name = id.name.as_str();
        if self.find(name).is_some() || self.has_value(name) {
            return None;
        }
        match name {
            "localStorage" => Some(false),
            "sessionStorage" => Some(true),
            _ => None,
        }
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
