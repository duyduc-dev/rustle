//! Array literals, properties and indexes.

use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::lower::{DOCUMENT_HELP, Lowered, Lowerer};
use oxc_ast::ast as js;
use oxc_span::GetSpan;

impl Lowerer {
    pub(crate) fn array_literal(&mut self, node: &js::ArrayExpression) -> Lowered<ExprKind> {
        let mut elements = Vec::new();
        for element in &node.elements {
            if let js::ArrayExpressionElement::SpreadElement(spread) = element {
                let value = self.expression(&spread.argument)?;
                elements.push(Expr {
                    pos: self.position(spread.span),
                    kind: ExprKind::Spread(Box::new(value)),
                });
                continue;
            }
            let Some(expression) = element.as_expression() else {
                return Err(self.error(element.span(), "empty slots are not supported in arrays"));
            };
            elements.push(self.expression(expression)?);
        }
        Ok(ExprKind::Array(elements))
    }

    /// `object.property`
    pub(crate) fn member(&mut self, node: &js::StaticMemberExpression) -> Lowered<ExprKind> {
        let span = node.span;
        let property = node.property.name.as_str();
        if matches!(node.object, js::Expression::Super(_)) {
            return self.super_member(node);
        }
        if node.optional && self.substitute(node.object.span()).is_none() {
            return Err(self.error(span, "optional chaining `?.` is not supported"));
        }
        if let Some(name) = self.enum_value_object(&node.object)? {
            let declared = self.enum_declared(&name).expect("an enum that was found");
            if !declared
                .members
                .iter()
                .any(|member| member.name == property)
            {
                let written = &declared.name;
                let message = format!("`{property}` is not a member of the enum `{written}`");
                return Err(self.error(span, message));
            }
            return Ok(ExprKind::EnumMember {
                name,
                member: property.to_string(),
            });
        }
        if self.is_document(&node.object) && property == "body" {
            self.uses_dom.set(true);
            return Ok(ExprKind::Document {
                op: crate::ast::DomOp::Body,
                args: Vec::new(),
            });
        }
        if self.is_document(&node.object) {
            return Err(self
                .error(span, format!("`document.{property}` is not supported"))
                .with_help(DOCUMENT_HELP));
        }
        if self.is_console(&node.object) {
            return Err(self.console_value(span));
        }
        if self.is_number_object(&node.object) {
            return self.number_constant(node);
        }
        if self.is_math(&node.object) {
            return self.math_constant(node);
        }
        if property == "value"
            && let Some(view) = first_of_view(&node.object)
        {
            // `m.keys().next().value` is `[...m.keys()].at(0)`: the first one, or
            // `undefined`. It copies them all, which a loop that stops early would not.
            let pos = self.position(span);
            let list = Expr {
                pos,
                kind: ExprKind::Array(vec![Expr {
                    pos,
                    kind: ExprKind::Spread(Box::new(self.expression(view)?)),
                }]),
            };
            let zero = Expr {
                pos,
                kind: ExprKind::Number(0.0),
            };
            return Ok(ExprKind::MethodCall {
                object: Box::new(list),
                method: "at".to_string(),
                args: vec![zero],
            });
        }
        if let Some(found) = self.static_member(node)? {
            return self.static_value(&found, node);
        }
        self.check_known_object(&node.object, property)?;
        Ok(ExprKind::Member {
            object: Box::new(self.expression(&node.object)?),
            property: property.to_string(),
        })
    }

    /// `object[index]`
    pub(crate) fn index(&mut self, node: &js::ComputedMemberExpression) -> Lowered<ExprKind> {
        if node.optional && self.substitute(node.object.span()).is_none() {
            return Err(self.error(node.span, "optional chaining `?.` is not supported"));
        }
        // `Color[value]`: the name of a numeric enum's member.
        if let Some(name) = self.enum_value_object(&node.object)? {
            let declared = self.enum_declared(&name).expect("an enum that was found");
            if declared.text {
                let message = "a string enum has no reverse lookup, as in `Dir[value]`";
                return Err(self.error(node.span, message));
            }
            return Ok(ExprKind::EnumName {
                name,
                index: Box::new(self.expression(&node.expression)?),
            });
        }
        Ok(ExprKind::Index {
            object: Box::new(self.expression(&node.object)?),
            index: Box::new(self.expression(&node.expression)?),
        })
    }
}

/// For `x.keys().next()` or `x.values().next()`, the `x.keys()` or `x.values()`.
fn first_of_view<'a, 'b>(object: &'b js::Expression<'a>) -> Option<&'b js::Expression<'a>> {
    let js::Expression::CallExpression(next) = object else {
        return None;
    };
    let js::Expression::StaticMemberExpression(callee) = &next.callee else {
        return None;
    };
    if callee.property.name != "next" || !next.arguments.is_empty() || callee.optional {
        return None;
    }
    let js::Expression::CallExpression(view) = &callee.object else {
        return None;
    };
    let js::Expression::StaticMemberExpression(name) = &view.callee else {
        return None;
    };
    let is_view = matches!(name.property.name.as_str(), "keys" | "values");
    (is_view && view.arguments.is_empty() && !name.optional).then_some(&callee.object)
}
