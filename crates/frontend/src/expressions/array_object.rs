//! `Array.from`.

use crate::ast::{Expr, ExprKind, NumberFn};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};
use oxc_span::GetSpan;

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
        let message = "of `Array`, only `Array.from(items)` and \
                       `Array.from({ length: n }, (_, i) => ...)` are supported";
        if method == "from"
            && let [js::Argument::ObjectExpression(object), callback] = &node.arguments[..]
        {
            return self.array_from_length(object, callback);
        }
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

    /// `Array.from({ length: n }, (_, i) => item)`: the numbers from 0 to `n`
    /// made into items by the callback, written as `range(n).map(callback)`.
    fn array_from_length(
        &mut self,
        object: &js::ObjectExpression,
        callback: &js::Argument,
    ) -> Lowered<ExprKind> {
        let js::Argument::ArrowFunctionExpression(arrow) = callback else {
            return Err(self.error(
                callback.span(),
                "the second argument must be an arrow function",
            ));
        };
        // JS passes `undefined` as the first argument, so the callback must not
        // use it: its name starts with `_`.
        let ignored = arrow.params.items.first().is_some_and(|param| {
            matches!(&param.pattern, js::BindingPattern::BindingIdentifier(id)
                if id.name.starts_with('_'))
        });
        if !ignored {
            let message = "the first parameter of the callback is always `undefined`: write `_`";
            return Err(self.error(arrow.span, message));
        }
        let [js::ObjectPropertyKind::ObjectProperty(property)] = &object.properties[..] else {
            return Err(self.error(object.span, "write `{ length: n }` and nothing else"));
        };
        let named =
            matches!(&property.key, js::PropertyKey::StaticIdentifier(key) if key.name == "length");
        if !named || property.kind != js::PropertyKind::Init || property.method {
            return Err(self.error(object.span, "write `{ length: n }` and nothing else"));
        }
        let length = self.expression(&property.value)?;
        let callback = self.expression(callback.to_expression())?;
        let range = Expr {
            pos: length.pos,
            kind: ExprKind::NumberOp {
                func: NumberFn::Range,
                args: vec![length],
            },
        };
        Ok(ExprKind::MethodCall {
            object: Box::new(range),
            method: "map".to_string(),
            args: vec![callback],
        })
    }

    /// Does the file give `name` no meaning of its own here?
    fn collection_free(&self, name: &str) -> bool {
        self.find(name).is_none() && !self.has_value(name) && !self.has_type(name)
    }
}
