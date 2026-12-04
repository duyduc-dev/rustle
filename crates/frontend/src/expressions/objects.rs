//! Object literals and `new`.

use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::ast::Property;
use crate::ast::Type;
use crate::ast::TypeKind;
use crate::lower::Body;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::types::count;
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
        if let Some(class) = crate::types::ERRORS
            .iter()
            .find(|error| **error == name && !self.has_type(name) && self.find(name).is_none())
        {
            if node.type_arguments.is_some() || node.arguments.len() > 1 {
                let message = format!("`new {class}(...)` takes only a message");
                return Err(self.error(node.span, message));
            }
            let message = match self.arguments(&node.arguments)?.pop() {
                Some(message) => message,
                None => Expr {
                    pos: self.position(node.span),
                    kind: ExprKind::String(Vec::new()),
                },
            };
            return Ok(ExprKind::NewError {
                class: (*class).to_string(),
                message: Box::new(message),
            });
        }
        if name == "Array" && !self.has_type(name) && self.find(name).is_none() {
            let message = if node.arguments.len() == 1 {
                "`new Array(n)` makes an array of holes: write `new Array(n).fill(value)`"
            } else {
                "`new Array(...)` takes the length only: write `[1, 2]` for items"
            };
            return Err(self.error(node.span, message));
        }
        if name == "Date" && !self.has_type(name) && self.find(name).is_none() {
            return self.new_date(node);
        }
        if name == "RegExp" && !self.has_type(name) && self.find(name).is_none() {
            return self.new_regexp(node);
        }
        if self.weak_named(name) {
            let ty = match node.type_arguments.as_deref() {
                Some(arguments) => Some(self.weak_type(node.span, Some(arguments))?),
                None => None,
            };
            let [argument] = &node.arguments[..] else {
                return Err(self.error(
                    node.span,
                    "`new WeakRef` takes one argument: what to point to",
                ));
            };
            let Some(value) = argument.as_expression() else {
                return Err(self.error(node.span, "`...` is not supported here"));
            };
            return Ok(ExprKind::NewWeak {
                ty,
                value: Box::new(self.expression(value)?),
            });
        }
        let found = self.named_object(name);
        match found.map(|(class, kind)| (class.to_string(), kind)) {
            Some((class, TypeKind::Class)) if self.find(name).is_none() => {
                let type_args = self.type_arguments_of_new(node, name, &class)?;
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
                    type_args,
                    args: self.spreadable(&node.arguments)?,
                })
            }
            // A class that others extend: the class is behind its interface.
            Some((class, TypeKind::Interface)) if self.bases.contains(&class) => {
                if self.abstract_classes.contains(&class) {
                    let message =
                        format!("cannot create an instance of the abstract class `{name}`");
                    return Err(self.error(callee.span, message));
                }
                Ok(ExprKind::New {
                    class: format!("__{class}"),
                    type_args: Vec::new(),
                    args: self.spreadable(&node.arguments)?,
                })
            }
            Some((_, TypeKind::Interface)) => Err(self.error(
                callee.span,
                format!("`{name}` is an interface: write an object literal `{{ ... }}`"),
            )),
            _ => Err(self.error(callee.span, format!("cannot find class `{name}`"))),
        }
    }

    /// The types written in `new Box<number>(...)`. A generic class needs them.
    fn type_arguments_of_new(
        &self,
        node: &js::NewExpression,
        name: &str,
        class: &str,
    ) -> Lowered<Vec<Type>> {
        let wanted = self.generic_types.get(class).copied();
        match (wanted, node.type_arguments.as_deref()) {
            (None, None) => Ok(Vec::new()),
            (None, Some(_)) => {
                Err(self.error(node.span, format!("`{name}` has no type parameters")))
            }
            // The checker works the types out, from the arguments or from the type
            // that is wanted.
            (Some(_), None) => Ok(Vec::new()),
            (Some(wanted), Some(arguments)) => {
                if arguments.params.len() != wanted {
                    let message = format!(
                        "`{name}` expects {}, found {}",
                        count(wanted),
                        arguments.params.len()
                    );
                    return Err(self.error(arguments.span, message));
                }
                arguments
                    .params
                    .iter()
                    .map(|argument| self.held_type(argument))
                    .collect()
            }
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
                        computed: None,
                        value: Expr {
                            pos,
                            kind: ExprKind::Spread(Box::new(value)),
                        },
                    });
                    continue;
                }
            };
            if property.kind != js::PropertyKind::Init {
                return Err(self.error(
                    property.span,
                    "getters and setters in object literals are not supported: use a class",
                ));
            }
            // A quoted name is only useful for a `Record`: no field has one.
            let mut computed = None;
            let (name, key_span) = match &property.key {
                js::PropertyKey::StaticIdentifier(key) => (key.name.to_string(), key.span),
                // `{ 1: "a" }`: JavaScript keeps the name as the text of the number.
                js::PropertyKey::StaticNumericLiteral(key)
                    if key.value.fract() == 0.0
                        && (0.0..=9_007_199_254_740_991.0).contains(&key.value) =>
                {
                    ((key.value as u64).to_string(), key.span)
                }
                // `[Color.Red]: ...`: the property is named by the member's value.
                key if key
                    .as_expression()
                    .and_then(|expression| self.enum_key_text(expression))
                    .is_some() =>
                {
                    let text = key.as_expression().and_then(|e| self.enum_key_text(e));
                    (text.unwrap_or_default(), property.span)
                }
                js::PropertyKey::StaticStringLiteral(key) => {
                    (key.value.as_str().unwrap_or("").to_string(), key.span)
                }
                // `[key]: ...`: worked out when the literal runs.
                key if key.as_expression().is_some() => {
                    let expression = key.as_expression().expect("just checked");
                    computed = Some(self.expression(expression)?);
                    (String::new(), property.span)
                }
                _ => return Err(self.error(property.span, "property names must be plain names")),
            };
            properties.push(Property {
                name,
                computed,
                pos: self.position(key_span),
                // In the shorthand `{ x }` the value is the variable `x`.
                value: match &property.value {
                    Expression::FunctionExpression(function) if property.method => {
                        self.literal_method(function)?
                    }
                    value => self.expression(value)?,
                },
            });
        }
        Ok(ExprKind::Object(properties))
    }

    /// `name() { ... }` in an object literal, which is a property that holds a
    /// function. In JavaScript `this` in it would be the object.
    fn literal_method(&mut self, node: &js::Function) -> Lowered<Expr> {
        let unsupported = if node.r#async {
            Some("async functions are not supported yet")
        } else if node.generator {
            Some("generator functions are not supported")
        } else if node.type_parameters.is_some() {
            Some("generic functions are not supported yet")
        } else if node.this_param.is_some() {
            Some("`this` parameters are not supported")
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(node.span, message));
        }
        let pos = self.position(node.span);
        let body = node.body.as_ref().expect("a method has a body");
        let returns = match &node.return_type {
            Some(annotation) => Some(self.return_type(&annotation.type_annotation)?),
            None => None,
        };
        let outer = (self.in_class, self.in_literal_method);
        (self.in_class, self.in_literal_method) = (false, true);
        let kind = self.closure_of(&node.params, returns, Body::Block(body), node.span);
        (self.in_class, self.in_literal_method) = outer;
        Ok(Expr { pos, kind: kind? })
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
