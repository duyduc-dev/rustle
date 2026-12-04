//! What each name of a pattern takes: a property, an item or the items that are
//! left.

use crate::ast::{Expr, ExprKind, Pos, Stmt, StmtKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, BindingPattern, PropertyKey};
use oxc_span::GetSpan;

impl Lowerer {
    pub(crate) fn properties_of(
        &mut self,
        object: &js::ObjectPattern,
        source: &Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        if let Some(rest) = &object.rest {
            let message = "`...rest` is not supported in an object pattern";
            let help = "an object in tsrs has a declared type, and the leftover fields have none: \
                        take each field by name";
            return Err(self.error(rest.span, message).with_help(help));
        }
        for property in &object.properties {
            let PropertyKey::StaticIdentifier(key) = &property.key else {
                return Err(self.error(property.span, "property names must be plain names"));
            };
            let pos = self.position(property.span);
            let value = Expr {
                pos,
                kind: ExprKind::Member {
                    object: Box::new(source.clone()),
                    property: key.name.to_string(),
                },
            };
            self.part(&property.value, value, None, out)?;
        }
        Ok(())
    }

    pub(crate) fn items_of(
        &mut self,
        array: &js::ArrayPattern,
        source: &Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        for (at, element) in array.elements.iter().enumerate() {
            // `[, second]` skips the first.
            let Some(element) = element else { continue };
            let pos = self.position(element.span());
            let position = Expr {
                pos,
                kind: ExprKind::Number(at as f64),
            };
            let item = Expr {
                pos,
                kind: ExprKind::Index {
                    object: Box::new(source.clone()),
                    index: Box::new(position.clone()),
                },
            };
            // With a default, there may be no item there.
            let looked = self.method_of(source, "at", position, pos);
            self.part(element, item, Some(looked), out)?;
        }
        if let Some(rest) = &array.rest {
            let pos = self.position(rest.span);
            let from = Expr {
                pos,
                kind: ExprKind::Number(array.elements.len() as f64),
            };
            let items = self.method_of(source, "slice", from, pos);
            self.part(&rest.argument, items, None, out)?;
        }
        Ok(())
    }

    fn method_of(&self, source: &Expr, method: &str, argument: Expr, pos: Pos) -> Expr {
        Expr {
            pos,
            kind: ExprKind::MethodCall {
                object: Box::new(source.clone()),
                method: method.to_string(),
                args: vec![argument],
            },
        }
    }

    /// One name, which takes `value`; or, if it has a default, what is `found`
    /// where that may be missing.
    fn part(
        &mut self,
        pattern: &BindingPattern,
        value: Expr,
        found: Option<Expr>,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let nested = "nested patterns are not supported in a destructuring";
        let (id, value) = match pattern {
            BindingPattern::BindingIdentifier(id) => (id, value),
            BindingPattern::AssignmentPattern(node) => {
                let BindingPattern::BindingIdentifier(id) = &node.left else {
                    return Err(self.error(node.left.span(), nested));
                };
                let pos = value.pos;
                let fallback = self.expression(&node.right)?;
                let kind = ExprKind::Defaulted {
                    value: Box::new(found.unwrap_or(value)),
                    fallback: Box::new(fallback),
                    name: id.name.to_string(),
                };
                (id, Expr { pos, kind })
            }
            // A pattern inside a pattern takes its parts from the value, which is
            // a chain of reads of the source.
            BindingPattern::ObjectPattern(object) => {
                return self.properties_of(object, &value, out);
            }
            BindingPattern::ArrayPattern(array) => return self.items_of(array, &value, out),
        };
        let name = id.name.as_str();
        self.mark_initialized(name);
        let binding = self.variable(name, id.span)?;
        out.push(Stmt {
            pos: value.pos,
            kind: StmtKind::Part {
                id: binding.id,
                name: name.to_string(),
                value,
            },
        });
        Ok(())
    }
}
