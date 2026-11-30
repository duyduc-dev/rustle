//! `Array.from`.

use crate::ast::{Expr, ExprKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};

impl Lowerer {
    /// Is this the built-in `Array`?
    pub(crate) fn is_array_object(&self, object: &Expression) -> bool {
        matches!(object, Expression::Identifier(id)
            if id.name == "Array" && self.collection_free("Array"))
    }

    /// `Array.from(items)`, which is `[...items]`.
    pub(crate) fn array_from(
        &mut self,
        node: &js::CallExpression,
        method: &str,
    ) -> Lowered<ExprKind> {
        let message = "of `Array`, only `Array.from(items)` is supported";
        if method != "from" || node.arguments.len() != 1 {
            return Err(self.error(node.span, message));
        }
        let mut args = self.arguments(&node.arguments)?;
        let items = args.pop().expect("there is one");
        Ok(ExprKind::Array(vec![Expr {
            pos: items.pos,
            kind: ExprKind::Spread(Box::new(items)),
        }]))
    }

    /// Does the file give `name` no meaning of its own here?
    fn collection_free(&self, name: &str) -> bool {
        self.find(name).is_none()
            && !self.globals.contains_key(name)
            && !self.types.contains_key(name)
            && !self.function_names.contains(name)
    }
}
