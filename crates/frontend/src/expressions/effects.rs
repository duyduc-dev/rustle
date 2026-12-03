//! `i++`, `--i`, `a = b` and the like used as a value.

use crate::ast::{Expr, ExprKind, StmtKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::Expression;
use oxc_span::GetSpan;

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

/// Reading it again gives the same object, and does nothing.
fn is_plain_place(object: &Expr) -> bool {
    matches!(
        object.kind,
        ExprKind::This | ExprKind::Variable { .. } | ExprKind::Global(_)
    )
}
