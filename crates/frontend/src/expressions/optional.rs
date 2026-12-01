//! `?.`
//!
//! `a?.b.c` becomes "`a`, and if it is not `null`, `it.b.c`". It is allowed only
//! where the `undefined` that JS gives cannot be told from `null`: before `??`,
//! beside `===` and `!==`, and as a statement.

use crate::ast::{Expr, ExprKind, Pos};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, ChainElement, Expression};
use oxc_span::{GetSpan, Span};

/// The part before the first `?.` found going down from the end of a chain.
fn before_optional<'a, 'b>(
    lowerer: &Lowerer,
    expression: &'b Expression<'a>,
) -> Option<&'b Expression<'a>> {
    match expression {
        Expression::CallExpression(call) => before_optional(lowerer, &call.callee),
        Expression::StaticMemberExpression(member) => {
            let open = member.optional && lowerer.substitute(member.object.span()).is_none();
            if open {
                Some(&member.object)
            } else {
                before_optional(lowerer, &member.object)
            }
        }
        Expression::ComputedMemberExpression(member) => {
            let open = member.optional && lowerer.substitute(member.object.span()).is_none();
            if open {
                Some(&member.object)
            } else {
                before_optional(lowerer, &member.object)
            }
        }
        _ => None,
    }
}

impl Lowerer {
    /// An expression that may contain `?.`, in a place that allows it.
    pub(crate) fn maybe_chain(&mut self, expression: &Expression) -> Lowered<Expr> {
        match expression.without_parentheses() {
            Expression::ChainExpression(node) => self.chain(node),
            _ => self.expression(expression),
        }
    }

    pub(crate) fn chain(&mut self, node: &js::ChainExpression) -> Lowered<Expr> {
        let pos = self.position(node.span);
        match &node.expression {
            ChainElement::StaticMemberExpression(member) => {
                let base = if member.optional {
                    Some(&member.object)
                } else {
                    before_optional(self, &member.object)
                };
                let Some(base) = base else {
                    return self.optional_call(member.span);
                };
                self.optional(pos, base, &|lowerer| lowerer.member(member))
            }
            ChainElement::CallExpression(call) => {
                let Some(base) = before_optional(self, &call.callee) else {
                    return self.optional_call(call.span);
                };
                self.optional(pos, base, &|lowerer| lowerer.call(call))
            }
            ChainElement::ComputedMemberExpression(member) => {
                let base = if member.optional {
                    Some(&member.object)
                } else {
                    before_optional(self, &member.object)
                };
                let Some(base) = base else {
                    return self.optional_call(member.span);
                };
                self.optional(pos, base, &|lowerer| lowerer.index(member))
            }
            other => Err(self.error(other.span(), "this cannot follow `?.`")),
        }
    }

    /// For a chain whose only `?.` stands before a call.
    fn optional_call<T>(&self, span: Span) -> Lowered<T> {
        Err(self.error(span, "optional calls `?.()` are not supported"))
    }

    /// `base?.rest`, where `rest` lowers the whole chain with `base` replaced.
    fn optional(
        &mut self,
        pos: Pos,
        base: &Expression,
        // A closure behind `&dyn`: with `impl Fn`, each level of this recursion
        // would be a different function to compile, without end.
        rest: &dyn Fn(&mut Lowerer) -> Lowered<ExprKind>,
    ) -> Lowered<Expr> {
        // There may be another `?.` further down.
        let object = match before_optional(self, base) {
            Some(deeper) => {
                let base_pos = self.position(base.span());
                self.optional(base_pos, deeper, &|lowerer| {
                    Ok(lowerer.expression(base)?.kind)
                })?
            }
            None => self.expression(base)?,
        };
        let id = self.next_id;
        self.next_id += 1;
        self.substitutes.push((base.span(), id));
        let body = rest(self);
        self.substitutes.pop();
        Ok(Expr {
            pos,
            kind: ExprKind::Optional {
                object: Box::new(object),
                id,
                name: format!("__it{id}"),
                body: Box::new(Expr { pos, kind: body? }),
            },
        })
    }

    /// The variable that stands for the source text at `span`, if any does.
    pub(crate) fn substitute(&self, span: Span) -> Option<ExprKind> {
        let found = self.substitutes.iter().rev().find(|(at, _)| *at == span);
        found.map(|&(_, id)| ExprKind::Variable {
            id,
            name: format!("__it{id}"),
        })
    }
}
