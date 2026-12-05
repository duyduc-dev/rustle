//! JavaScript's `Object.keys` and `Object.values`, for a `Record`.

use crate::ast::{Expr, ExprKind, ObjectViewKind, Property};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, Expression};
use oxc_span::GetSpan;

impl Lowerer {
    /// Is this JavaScript's `Object`, not something of the same name that the
    /// file declares?
    pub(crate) fn is_object_global(&self, expression: &Expression) -> bool {
        matches!(expression, Expression::Identifier(id)
            if id.name == "Object"
                && self.find("Object").is_none()
                && !self.has_value("Object")
                && !self.has_type("Object"))
    }

    /// `Object.assign({}, a, { b: 1 })`, written as `{ ...a, b: 1 }`. Copying into an
    /// object that already exists would change it, which a literal cannot say.
    fn object_assign(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let empty = matches!(arguments.first(),
            Some(js::Argument::ObjectExpression(object)) if object.properties.is_empty());
        if !empty {
            let message = "`Object.assign` is only supported with `{}` first, as in \
                           `Object.assign({}, a, b)`: write `{ ...a, ...b }` or assign the fields";
            return Err(self.error(callee.span, message));
        }
        if arguments.len() == 1 {
            let message = "`Object.assign` needs the objects to copy: `Object.assign({}, a, b)`";
            return Err(self.error(callee.span, message));
        }
        let mut properties = Vec::new();
        for argument in &arguments[1..] {
            let Some(source) = argument.as_expression() else {
                return Err(self.error(callee.span, "`...` is not supported here"));
            };
            // A literal gives its own properties; anything else is copied from.
            if let js::Expression::ObjectExpression(literal) = source {
                if let ExprKind::Object(own) = self.object_literal(literal)? {
                    properties.extend(own);
                }
                continue;
            }
            let pos = self.position(source.span());
            let value = self.expression(source)?;
            properties.push(Property {
                name: "...".to_string(),
                pos,
                value: Expr {
                    pos,
                    kind: ExprKind::Spread(Box::new(value)),
                },
                computed: None,
            });
        }
        Ok(ExprKind::Object(properties))
    }

    /// `Object.freeze({ ... })` and `Object.freeze([ ... ])`. Only a value written out
    /// can be frozen, as nothing could stop the other handles to a variable's object.
    fn object_freeze(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let written_out = |argument: &js::Argument| {
            matches!(
                argument.as_expression(),
                Some(js::Expression::ObjectExpression(_) | js::Expression::ArrayExpression(_))
            )
        };
        let [argument] = arguments else {
            return Err(self.error(callee.span, "`Object.freeze` takes one argument"));
        };
        if !written_out(argument) {
            return Err(self
                .error(
                    callee.span,
                    "`Object.freeze` takes an object or a list written out",
                )
                .with_help("`Object.freeze({ ... })` or `Object.freeze([ ... ])`"));
        }
        let Some(value) = argument.as_expression() else {
            unreachable!("checked above");
        };
        Ok(ExprKind::Freeze(Box::new(self.expression(value)?)))
    }

    /// `Object.keys(Color)` and `Object.values(Color)` of an enum written out as an
    /// array of its names, or of its members. Only for a text enum: a number enum
    /// also lists the numbers back to the names in JS, in an order of its own.
    fn enum_listing(
        &mut self,
        callee: &js::StaticMemberExpression,
        name: &str,
        object: &Expression,
    ) -> Lowered<Option<ExprKind>> {
        let Some(enum_name) = self.enum_object(object) else {
            return Ok(None);
        };
        let declared = self
            .enum_declared(&enum_name)
            .expect("an enum that was found");
        if !declared.text {
            let message = format!(
                "`Object.{name}` of the number enum `{}` is not supported: JS lists the numbers too",
                declared.name
            );
            return Err(self
                .error(callee.span, message)
                .with_help("write the members out: `[Color.Red, Color.Green]`"));
        }
        let pos = self.position(callee.span);
        let items = declared
            .members
            .iter()
            .map(|member| Expr {
                pos,
                kind: match name {
                    "keys" => ExprKind::String(member.name.encode_utf16().collect()),
                    _ => ExprKind::EnumMember {
                        name: enum_name.clone(),
                        member: member.name.clone(),
                    },
                },
            })
            .collect();
        Ok(Some(ExprKind::Array(items)))
    }

    /// `Object.name(arguments)`
    pub(crate) fn object_call(
        &mut self,
        callee: &js::StaticMemberExpression,
        arguments: &[js::Argument],
    ) -> Lowered<ExprKind> {
        let name = callee.property.name.as_str();
        if name == "assign" {
            return self.object_assign(callee, arguments);
        }
        if name == "freeze" {
            return self.object_freeze(callee, arguments);
        }
        // `Object.hasOwn(record, key)` is `key in record`.
        if name == "hasOwn" {
            let [object, key] = arguments else {
                let message = "`Object.hasOwn` takes two arguments: the record and the key";
                return Err(self.error(callee.span, message));
            };
            let (Some(object), Some(key)) = (object.as_expression(), key.as_expression()) else {
                return Err(self.error(callee.span, "`...` is not supported here"));
            };
            return Ok(ExprKind::In {
                key: Box::new(self.expression(key)?),
                object: Box::new(self.expression(object)?),
            });
        }
        if matches!(name, "keys" | "values")
            && let [argument] = arguments
            && let Some(object) = argument.as_expression()
            && let Some(listed) = self.enum_listing(callee, name, object)?
        {
            return Ok(listed);
        }
        let view = match name {
            "keys" => ObjectViewKind::Keys,
            "values" => ObjectViewKind::Values,
            "entries" => ObjectViewKind::Entries,
            "fromEntries" => ObjectViewKind::FromEntries,
            _ => {
                let message = format!("`Object.{name}` is not supported");
                return Err(self.error(callee.span, message).with_help(
                    "`Object` has `keys`, `values` and `entries`, for a `Record`, `fromEntries`, `hasOwn` and `assign({}, ...)`, so far",
                ));
            }
        };
        let [argument] = arguments else {
            let message = format!("`Object.{name}` takes one argument");
            return Err(self.error(callee.span, message));
        };
        let Some(object) = argument.as_expression() else {
            return Err(self.error(callee.span, "`...` is not supported here"));
        };
        Ok(ExprKind::ObjectView {
            object: Box::new(self.expression(object)?),
            view,
        })
    }
}
