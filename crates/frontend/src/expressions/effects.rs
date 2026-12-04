//! `i++`, `--i`, `a = b` and the like used as a value.

use crate::ast::{Expr, ExprKind, Stmt, StmtKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, AssignmentTarget, Expression};
use oxc_span::GetSpan;
use oxc_syntax::operator::AssignmentOperator;

const HELP: &str = "`++`, `--` and `=` used as a value need a variable, or a field written as \
     `name.field` or `this.field`";

impl Lowerer {
    /// The assignment is lowered as the statement it would be, and the value is
    /// read from the place that it assigns: before it for `x++` and `x--`, and
    /// after it for the rest.
    pub(crate) fn effect_value(&mut self, expression: &Expression) -> Lowered<ExprKind> {
        let span = expression.span();
        let before = matches!(expression, Expression::UpdateExpression(node) if !node.prefix);
        let effect = self.effect(expression)?;
        // `target ??= value` is the target afterwards, which is never `null`.
        if let Expression::AssignmentExpression(node) = strip(expression)
            && (node.operator == AssignmentOperator::LogicalNullish
                || crate::statements::or_is_nullish(node))
        {
            return self.nullish_value(node, effect);
        }
        let pos = effect.pos;
        let read = match &effect.kind {
            StmtKind::Assign { id, name, .. } => {
                // A scan of the statements cannot see an assignment inside an
                // expression, so this tells it (as for a variable that an arrow
                // function assigns) that the variable changes in unseen places:
                // it is then no loop counter.
                self.assigned_by_closures.insert(*id);
                ExprKind::Variable {
                    id: *id,
                    name: name.clone(),
                }
            }
            StmtKind::AssignGlobal { name, .. } => ExprKind::Global(name.clone()),
            StmtKind::AssignField { object, field, .. } if is_plain_place(object) => {
                ExprKind::Member {
                    object: Box::new(object.clone()),
                    property: field.clone(),
                }
            }
            _ => return Err(self.error(span, HELP)),
        };
        Ok(ExprKind::Effect {
            effect: Box::new(effect),
            read: Box::new(Expr { pos, kind: read }),
            before,
        })
    }
}

/// Without the parentheses around it.
fn strip<'a, 'b>(expression: &'b Expression<'a>) -> &'b Expression<'a> {
    match expression {
        Expression::ParenthesizedExpression(inner) => strip(&inner.expression),
        other => other,
    }
}

impl Lowerer {
    /// `(target ??= value)`: the `if` that assigns, then the target read as
    /// present.
    fn nullish_value(
        &mut self,
        node: &js::AssignmentExpression,
        effect: Stmt,
    ) -> Lowered<ExprKind> {
        let pos = effect.pos;
        let place = match &node.left {
            AssignmentTarget::AssignmentTargetIdentifier(target) => {
                self.name_read(target.name.as_str(), target.span)?
            }
            AssignmentTarget::StaticMemberExpression(member) => Expr {
                pos,
                kind: self.member(member)?,
            },
            AssignmentTarget::ComputedMemberExpression(member) => Expr {
                pos,
                kind: self.index(member)?,
            },
            _ => return Err(self.error(node.span, HELP)),
        };
        if let ExprKind::Variable { id, .. } = &place.kind {
            // As for any assignment seen from inside an expression.
            self.assigned_by_closures.insert(*id);
        }
        let read = Expr {
            pos,
            kind: ExprKind::Present(Box::new(place)),
        };
        Ok(ExprKind::Effect {
            effect: Box::new(effect),
            read: Box::new(read),
            before: false,
        })
    }
}

/// Reading it again gives the same object, and does nothing.
fn is_plain_place(object: &Expr) -> bool {
    matches!(
        object.kind,
        ExprKind::This | ExprKind::Variable { .. } | ExprKind::Global(_)
    )
}
