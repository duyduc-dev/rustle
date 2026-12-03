//! `[a, b] = [b, a]`: the items of an array or tuple assigned to places.

use crate::ast::{Annotation, AssignOp, Expr, ExprKind, Pos, Stmt, StmtKind};
use crate::lower::{BAD_TARGET, Lowered, Lowerer};
use oxc_ast::ast::{ArrayAssignmentTarget, AssignmentExpression, AssignmentTarget, Expression};
use oxc_span::{GetSpan, Span};

impl Lowerer {
    /// `target = value` for one place, with the value already lowered.
    fn assign_to(
        &mut self,
        target: &AssignmentTarget,
        span: Span,
        value: Expr,
    ) -> Lowered<StmtKind> {
        let op = AssignOp::Set;
        match target {
            AssignmentTarget::AssignmentTargetIdentifier(target) => {
                self.assignment(target.name.as_str(), target.span, op, value)
            }
            AssignmentTarget::ComputedMemberExpression(member) if !member.optional => {
                Ok(StmtKind::AssignElement {
                    object: self.expression(&member.object)?,
                    index: self.expression(&member.expression)?,
                    op,
                    value,
                })
            }
            AssignmentTarget::StaticMemberExpression(member) if !member.optional => {
                self.member_assignment(member, op, |_| Ok(value))
            }
            AssignmentTarget::ArrayAssignmentTarget(_)
            | AssignmentTarget::ObjectAssignmentTarget(_) => {
                Err(self.error(span, "nested patterns are not supported in a destructuring"))
            }
            _ => Err(self.error(span, BAD_TARGET)),
        }
    }

    /// `[a, b] = value;`: `value` is worked out first, and then each place takes
    /// its item, so `[a, b] = [b, a]` swaps. Written as a block of statements.
    pub(crate) fn array_assignment(
        &mut self,
        node: &AssignmentExpression,
        array: &ArrayAssignmentTarget,
        pos: Pos,
    ) -> Lowered<Stmt> {
        if let Some(rest) = &array.rest {
            return Err(self.error(rest.span, "`...` is not supported in an assignment pattern"));
        }
        // The places, with a gap where the pattern skips an item.
        let mut places: Vec<Option<&AssignmentTarget>> = Vec::new();
        for element in &array.elements {
            places.push(match element {
                None => None,
                Some(element) => match element.as_assignment_target() {
                    Some(target) => Some(target),
                    None => {
                        let message = "default values are not supported in an assignment pattern";
                        return Err(self.error(element.span(), message));
                    }
                },
            });
        }
        let mut out = Vec::new();
        let items = self.items_to_assign(&node.right, places.len(), pos, &mut out)?;
        for (place, item) in places.into_iter().zip(items) {
            let Some(place) = place else { continue };
            let kind = self.assign_to(place, place.span(), item)?;
            out.push(Stmt { pos, kind });
        }
        Ok(Stmt {
            pos,
            kind: StmtKind::Block(out),
        })
    }

    /// What each place takes, held in variables of tsrs's own so that it is all
    /// worked out before any place changes.
    fn items_to_assign(
        &mut self,
        right: &Expression,
        count: usize,
        pos: Pos,
        out: &mut Vec<Stmt>,
    ) -> Lowered<Vec<Expr>> {
        let hold = |this: &mut Self, value: Expr, out: &mut Vec<Stmt>| {
            let (read, id) = this.held_value("__item", pos);
            let ExprKind::Variable { name, .. } = &read.kind else {
                unreachable!("held_value makes a variable");
            };
            out.push(Stmt {
                pos,
                kind: StmtKind::Let {
                    id,
                    name: name.clone(),
                    ty: Annotation::FromValue { constant: true },
                    value,
                },
            });
            read
        };
        // An array written out with as many items as there are places: no array
        // is made, each item goes straight into a variable.
        if let Expression::ArrayExpression(literal) = right.without_parentheses()
            && literal.elements.len() == count
            && literal
                .elements
                .iter()
                .all(|item| item.as_expression().is_some())
        {
            let mut items = Vec::new();
            for item in &literal.elements {
                let value = self.expression(item.to_expression())?;
                items.push(hold(self, value, out));
            }
            return Ok(items);
        }
        let value = self.expression(right)?;
        let source = hold(self, value, out);
        Ok((0..count)
            .map(|at| Expr {
                pos,
                kind: ExprKind::Index {
                    object: Box::new(source.clone()),
                    index: Box::new(Expr {
                        pos,
                        kind: ExprKind::Number(at as f64),
                    }),
                },
            })
            .collect())
    }
}
