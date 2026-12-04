//! JavaScript's `Math`.

use crate::ast::{ExprKind, MathFn};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};

const FUNCTIONS: &str = "`Math` has `abs`, `min`, `max`, `floor`, `ceil`, `round`, `trunc`, \
     `sign`, `sqrt`, `pow`, `exp`, `log`, `log10`, `sin`, `cos`, `tan`, `atan2`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `cbrt`, `log2`, `log1p`, \
     `expm1`, `hypot`, `random`, `PI`, `E`, `LN2`, `LN10`, `LOG2E`, `LOG10E`, `SQRT2` and \
     `SQRT1_2` so far";

impl Lowerer {
    /// Is this JavaScript's `Math`, not something of the same name that the file
    /// declares?
    pub(crate) fn is_math(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "Math"
                && self.find("Math").is_none()
                && !self.has_value("Math")
                && !self.has_type("Math"))
    }

    /// Which clock `object.property()` reads, if it is one of the two.
    pub(crate) fn clock(&self, object: &Expression, property: &str) -> Option<MathFn> {
        let Expression::Identifier(id) = object else {
            return None;
        };
        let name = id.name.as_str();
        let own = self.find(name).is_some() || self.has_value(name) || self.has_type(name);
        match (name, property) {
            ("Date", "now") if !own => Some(MathFn::DateNow),
            ("performance", "now") if !own => Some(MathFn::PerformanceNow),
            _ => None,
        }
    }

    /// `Math.name(arguments)`
    pub(crate) fn math_call(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let name = callee.property.name.as_str();
        let Some(func) = MathFn::function(name) else {
            let message = match MathFn::constant(name) {
                Some(_) => format!("`Math.{name}` is a number, not a function"),
                None => format!("`Math.{name}` is not supported"),
            };
            return Err(self.error(callee.span, message).with_help(FUNCTIONS));
        };
        Ok(ExprKind::Math {
            func,
            args: self.spreadable(arguments)?,
        })
    }

    /// `Math.PI` and the like.
    pub(crate) fn math_constant(&mut self, node: &js::StaticMemberExpression) -> Lowered<ExprKind> {
        let name = node.property.name.as_str();
        let Some(func) = MathFn::constant(name) else {
            // `a.map(Math.floor)`: `(value) => Math.floor(value)`.
            if let Some(func) = MathFn::function(name) {
                return self.value_arrow(node.span, |_, value| ExprKind::Math {
                    func,
                    args: vec![value],
                });
            }
            let message = format!("`Math.{name}` is not supported");
            return Err(self.error(node.span, message).with_help(FUNCTIONS));
        };
        Ok(ExprKind::Math {
            func,
            args: Vec::new(),
        })
    }

    /// `base ** exponent`
    pub(crate) fn power(&mut self, node: &js::BinaryExpression) -> Lowered<ExprKind> {
        Ok(ExprKind::Math {
            func: MathFn::Power,
            args: vec![self.expression(&node.left)?, self.expression(&node.right)?],
        })
    }
}
