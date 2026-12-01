//! `a || b` as a value.

use crate::generator::Generator;
use tsrs_checker::typed::{Expr, ExprKind};

impl Generator {
    /// A block, so that the left side is worked out once.
    pub(crate) fn or_text(&mut self, left: &Expr, kept: &Expr, right: &Expr) -> String {
        let held = Expr {
            ty: left.ty.clone(),
            kind: ExprKind::Variable("__left".to_string()),
        };
        let first = self.expression(left);
        let counts = self.truthy(&held);
        let kept = self.expression(kept);
        let right = self.expression(right);
        format!("{{ let __left = {first}; if {counts} {{ {kept} }} else {{ {right} }} }}")
    }
}
