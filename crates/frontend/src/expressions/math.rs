//! JavaScript's `Math`.

use crate::ast::{ExprKind, MathFn};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};

const FUNCTIONS: &str = "`Math` has `abs`, `min`, `max`, `floor`, `ceil`, `round`, `trunc`, \
     `sign`, `sqrt`, `pow`, `exp`, `log`, `log10`, `sin`, `cos`, `tan`, `atan2`, `random`, \
     `PI` and `E` so far";

impl Lowerer {
    /// Is this JavaScript's `Math`, not something of the same name that the file
    /// declares?
    pub(crate) fn is_math(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "Math"
                && self.find("Math").is_none()
                && !self.globals.contains_key("Math")
                && !self.function_names.contains("Math")
                && !self.types.contains_key("Math"))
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
            args: self.arguments(arguments)?,
        })
    }

    /// `Math.PI` and the like.
    pub(crate) fn math_constant(&self, node: &js::StaticMemberExpression) -> Lowered<ExprKind> {
        let name = node.property.name.as_str();
        let Some(func) = MathFn::constant(name) else {
            let message = match MathFn::function(name) {
                Some(_) => format!("`Math.{name}` can only be called"),
                None => format!("`Math.{name}` is not supported"),
            };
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
