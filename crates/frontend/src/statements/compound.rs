//! `&=`, `<<=`, `??=` and the others that are written out as an operator and a
//! plain assignment.

use crate::ast::{AssignOp, BinaryOp, Expr, ExprKind, MathFn, Stmt, StmtKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, AssignmentTarget, Expression};
use oxc_span::GetSpan;
use oxc_syntax::operator::AssignmentOperator;

/// What `target op= value` stands for.
pub(crate) enum Compound {
    /// `target = target op value`
    With(BinaryOp),
    /// `target ??= value`: assigned only if the target is `null` or `undefined`.
    IfNull,
    /// `target **= value`
    Power,
}

pub(crate) fn compound(operator: AssignmentOperator) -> Option<Compound> {
    use AssignmentOperator as Written;
    use BinaryOp::*;
    Some(Compound::With(match operator {
        Written::BitwiseAnd => BitAnd,
        Written::BitwiseOR => BitOr,
        Written::BitwiseXOR => BitXor,
        Written::ShiftLeft => ShiftLeft,
        Written::ShiftRight => ShiftRight,
        Written::ShiftRightZeroFill => ShiftRightUnsigned,
        // As in JS, the right side runs only when it decides the result. JS
        // then also assigns nothing, which makes no difference here.
        Written::LogicalAnd => And,
        Written::LogicalOr => Or,
        Written::LogicalNullish => return Some(Compound::IfNull),
        Written::Exponential => return Some(Compound::Power),
        _ => return None,
    }))
}

impl Lowerer {
    pub(crate) fn compound_assignment(
        &mut self,
        node: &js::AssignmentExpression,
        kind: Compound,
    ) -> Lowered<Stmt> {
        let pos = self.position(node.span);
        // The target is read and then assigned, so reading it must do nothing
        // else.
        let simple = |object: &Expression| {
            matches!(
                object,
                Expression::Identifier(_) | Expression::ThisExpression(_)
            )
        };
        let current = match &node.left {
            AssignmentTarget::AssignmentTargetIdentifier(target) => {
                self.name_read(target.name.as_str(), target.span)?
            }
            AssignmentTarget::StaticMemberExpression(member)
                if !member.optional && simple(&member.object) =>
            {
                Expr {
                    pos,
                    kind: self.member(member)?,
                }
            }
            // `record[key] ??= value`: both are read again, so they must do nothing.
            AssignmentTarget::ComputedMemberExpression(member)
                if matches!(kind, Compound::IfNull)
                    && !member.optional
                    && pure(&member.object)
                    && pure(&member.expression) =>
            {
                Expr {
                    pos,
                    kind: self.index(member)?,
                }
            }
            _ => {
                let operator = node.operator.as_str();
                let message = format!("`{operator}` works on a variable or its field only");
                return Err(self
                    .error(node.left.span(), message)
                    .with_help("write the assignment out: `target = target ... value`"));
            }
        };
        let value = self.expression(&node.right)?;
        let value = match kind {
            Compound::With(op) => Expr {
                pos,
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(current),
                    right: Box::new(value),
                },
            },
            Compound::IfNull => value,
            Compound::Power => Expr {
                pos,
                kind: ExprKind::Math {
                    func: MathFn::Power,
                    args: vec![current, value],
                },
            },
        };
        let assign = match &node.left {
            AssignmentTarget::AssignmentTargetIdentifier(target) => {
                self.assignment(target.name.as_str(), target.span, AssignOp::Set, value)?
            }
            AssignmentTarget::StaticMemberExpression(member) => {
                self.member_assignment(member, AssignOp::Set, |_| Ok(value))?
            }
            AssignmentTarget::ComputedMemberExpression(member) => StmtKind::AssignElement {
                object: self.expression(&member.object)?,
                index: self.expression(&member.expression)?,
                op: AssignOp::Set,
                value,
            },
            _ => unreachable!("only these get this far"),
        };
        let assign = Stmt { pos, kind: assign };
        if !matches!(kind, Compound::IfNull) {
            return Ok(assign);
        }
        let current = match &node.left {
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
            _ => unreachable!("only these get this far"),
        };
        let null = Expr {
            pos,
            kind: ExprKind::NullOrUndefined,
        };
        let condition = Expr {
            pos,
            kind: ExprKind::Binary {
                op: BinaryOp::Equal,
                left: Box::new(current),
                right: Box::new(null),
            },
        };
        Ok(Stmt {
            pos,
            kind: StmtKind::If {
                condition,
                then_body: vec![assign],
                else_body: None,
            },
        })
    }
}

/// An expression that does nothing when it is read again: a name, a literal, `this`,
/// or a field of one.
fn pure(expression: &Expression) -> bool {
    match expression {
        Expression::Identifier(_)
        | Expression::ThisExpression(_)
        | Expression::NumericLiteral(_)
        | Expression::StringLiteral(_) => true,
        Expression::StaticMemberExpression(member) => !member.optional && pure(&member.object),
        Expression::ComputedMemberExpression(member) => {
            !member.optional && pure(&member.object) && pure(&member.expression)
        }
        Expression::ParenthesizedExpression(inner) => pure(&inner.expression),
        _ => false,
    }
}
