//! `Array.from` and `Array.of`.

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
        let message = "of `Array`, only `Array.from(items)`, `Array.from(items, fn)`, `Array.from({ length: n }, (_, i) => ...)`, \
                       `Array.of(a, b)` and `Array.isArray(x)` are supported";
        // `Array.of(a, b)` is `[a, b]`.
        if method == "of" {
            return Ok(ExprKind::Array(self.arguments(&node.arguments)?));
        }
        if method == "from"
            && let [js::Argument::ObjectExpression(object), callback] = &node.arguments[..]
        {
            return self.array_from_length(object, callback);
        }
        if method == "isArray" && node.arguments.len() == 1 {
            // The checker knows the type, and so the answer.
            let args = self.arguments(&node.arguments)?;
            return Ok(ExprKind::Call {
                callee: "Array.isArray".to_string(),
                args,
            });
        }
        if method != "from" || !(1..=2).contains(&node.arguments.len()) {
            return Err(self.error(node.span, message));
        }
        let mut args = self.arguments(&node.arguments)?;
        let callback = (args.len() == 2).then(|| args.pop().expect("there are two"));
        let items = args.pop().expect("there is one");
        let copy = Expr {
            pos: items.pos,
            kind: ExprKind::Array(vec![Expr {
                pos: items.pos,
                kind: ExprKind::Spread(Box::new(items)),
            }]),
        };
        // `Array.from(items, fn)` is `[...items].map(fn)`: `fn` gets the item and
        // its place, as `map` does.
        Ok(match callback {
            None => copy.kind,
            Some(callback) => ExprKind::MethodCall {
                object: Box::new(copy),
                method: "map".to_string(),
                args: vec![callback],
            },
        })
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
        if !ignored && !arrow.params.items.is_empty() {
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

    /// The length in `new Array(n)` or `Array(n)`, if that is what this is.
    fn sized_array<'a, 'b>(&self, object: &'b Expression<'a>) -> Option<&'b [js::Argument<'a>]> {
        let (callee, arguments) = match object {
            Expression::NewExpression(node) => (&node.callee, &node.arguments),
            Expression::CallExpression(node) if node.type_arguments.is_none() => {
                (&node.callee, &node.arguments)
            }
            _ => return None,
        };
        let Expression::Identifier(id) = callee else {
            return None;
        };
        (id.name == "Array" && self.collection_free("Array")).then_some(&arguments[..])
    }

    /// Is this `new Array(n)` or `Array(n)`, which `fill` is called on?
    pub(crate) fn is_sized_array(&self, object: &Expression) -> bool {
        self.sized_array(object).is_some()
    }

    /// `new Array(n).fill(value)`: the numbers from 0 to `n`, each made into the
    /// value. JavaScript shares the one
    /// value among all places, so only values that cannot tell are taken.
    pub(crate) fn array_fill(
        &mut self,
        node: &js::CallExpression,
        object: &Expression,
    ) -> Lowered<ExprKind> {
        let arguments = self.sized_array(object).expect("the caller checked");
        match arguments {
            [length] if !matches!(length, js::Argument::SpreadElement(_)) => {
                self.fill_with(node, length)
            }
            _ => {
                let message = "`new Array(...)` takes the length only: write `[1, 2]` for items";
                Err(self.error(object.span(), message))
            }
        }
    }

    fn fill_with(&mut self, node: &js::CallExpression, length: &js::Argument) -> Lowered<ExprKind> {
        let [value] = &node.arguments[..] else {
            let message = "`fill` takes one value: a start and an end are not supported";
            return Err(self.error(node.span, message));
        };
        let length = self.expression(length.to_expression())?;
        let value = self.expression(value.to_expression())?;
        Ok(ExprKind::NumberOp {
            func: NumberFn::Filled,
            args: vec![length, value],
        })
    }

    /// Does the file give `name` no meaning of its own here?
    fn collection_free(&self, name: &str) -> bool {
        self.find(name).is_none() && !self.has_value(name) && !self.has_type(name)
    }
}
