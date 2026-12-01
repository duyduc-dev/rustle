//! Object literals and `new`.

use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::ast::Property;
use crate::ast::TypeKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, Expression};

impl Lowerer {
    pub(crate) fn new_expression(&mut self, node: &js::NewExpression) -> Lowered<ExprKind> {
        let Expression::Identifier(callee) = &node.callee else {
            return Err(self.error(node.span, "`new` needs the name of a class"));
        };
        let name = callee.name.as_str();
        if let Some(set) = self.collection_named(name) {
            let ty = match node.type_arguments.as_deref() {
                Some(arguments) => Some(self.collection_type(set, node.span, Some(arguments))?),
                None => None,
            };
            return Ok(ExprKind::NewCollection {
                set,
                ty,
                args: self.arguments(&node.arguments)?,
            });
        }
        if node.type_arguments.is_some() {
            return Err(self.error(node.span, "generic classes are not supported yet"));
        }
        let found = self.named_object(name);
        match found.map(|(class, kind)| (class.to_string(), kind)) {
            Some((class, TypeKind::Class)) if self.find(name).is_none() => {
                if self.file().type_only.contains(name) {
                    let message = format!(
                        "`{name}` was imported with `import type`, so it can only be used as a \
                         type"
                    );
                    return Err(self
                        .error(callee.span, message)
                        .with_help("remove `type` from its import"));
                }
                Ok(ExprKind::New {
                    class,
                    args: self.arguments(&node.arguments)?,
                })
            }
            Some((_, TypeKind::Interface)) => Err(self.error(
                callee.span,
                format!("`{name}` is an interface: write an object literal `{{ ... }}`"),
            )),
            _ => Err(self.error(callee.span, format!("cannot find class `{name}`"))),
        }
    }

    pub(crate) fn object_literal(&mut self, node: &js::ObjectExpression) -> Lowered<ExprKind> {
        let mut properties = Vec::new();
        for property in &node.properties {
            let property = match property {
                js::ObjectPropertyKind::ObjectProperty(property) => property,
                js::ObjectPropertyKind::SpreadProperty(spread) => {
                    let pos = self.position(spread.span);
                    let value = self.expression(&spread.argument)?;
                    properties.push(Property {
                        // No property can be written with this name.
                        name: "...".to_string(),
                        pos,
                        value: Expr {
                            pos,
                            kind: ExprKind::Spread(Box::new(value)),
                        },
                    });
                    continue;
                }
            };
            if property.method || property.kind != js::PropertyKind::Init {
                return Err(self.error(
                    property.span,
                    "methods in object literals are not supported: use a class",
                ));
            }
            let js::PropertyKey::StaticIdentifier(key) = &property.key else {
                return Err(self.error(property.span, "property names must be plain names"));
            };
            properties.push(Property {
                name: key.name.to_string(),
                pos: self.position(key.span),
                // In the shorthand `{ x }` the value is the variable `x`.
                value: self.expression(&property.value)?,
            });
        }
        Ok(ExprKind::Object(properties))
    }

    pub(crate) fn check_known_object(&self, object: &Expression, property: &str) -> Lowered<()> {
        if let Expression::Identifier(id) = object {
            let name = id.name.as_str();
            if self.find(name).is_none() && !self.has_value(name) {
                return Err(self.error(id.span, format!("`{name}.{property}` is not supported")));
            }
        }
        Ok(())
    }
}
