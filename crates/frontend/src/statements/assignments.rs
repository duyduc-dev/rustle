//! Assignments, `++`, `--` and calls used as statements.

use crate::ast::AssignOp;
use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::ast::Stmt;
use crate::ast::StmtKind;
use crate::lower::BAD_TARGET;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::statements::compound::{Compound, compound, or_is_nullish};
use oxc_ast::ast::{AssignmentTarget, Expression, SimpleAssignmentTarget};
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{AssignmentOperator, UnaryOperator, UpdateOperator};

impl Lowerer {
    /// An expression in statement position: an assignment, `++`/`--`, or a call.
    pub(crate) fn effect(&mut self, expression: &Expression) -> Lowered<Stmt> {
        let span = expression.span();
        let pos = self.position(span);
        let kind = match expression {
            Expression::ParenthesizedExpression(node) => return self.effect(&node.expression),
            Expression::AssignmentExpression(node) => {
                if let AssignmentTarget::ArrayAssignmentTarget(array) = &node.left {
                    return self.array_assignment(node, array, pos);
                }
                if let Some(kind) = compound(node.operator) {
                    // `x ||= []` assigns only where `x` is empty: see `or_is_nullish`.
                    let kind = match kind {
                        Compound::With(_) if or_is_nullish(node) => Compound::IfNull,
                        other => other,
                    };
                    return self.compound_assignment(node, kind);
                }
                let op = match node.operator {
                    AssignmentOperator::Assign => AssignOp::Set,
                    AssignmentOperator::Addition => AssignOp::Add,
                    AssignmentOperator::Subtraction => AssignOp::Subtract,
                    AssignmentOperator::Multiplication => AssignOp::Multiply,
                    AssignmentOperator::Division => AssignOp::Divide,
                    AssignmentOperator::Remainder => AssignOp::Remainder,
                    other => {
                        return Err(self.error(
                            span,
                            format!("operator `{}` is not supported", other.as_str()),
                        ));
                    }
                };
                match &node.left {
                    AssignmentTarget::AssignmentTargetIdentifier(target) => {
                        let value = self.expression(&node.right)?;
                        self.assignment(target.name.as_str(), target.span, op, value)?
                    }
                    AssignmentTarget::ComputedMemberExpression(member) if !member.optional => {
                        // Lowered in the order JS evaluates them.
                        StmtKind::AssignElement {
                            object: self.expression(&member.object)?,
                            index: self.expression(&member.expression)?,
                            op,
                            value: self.expression(&node.right)?,
                        }
                    }
                    AssignmentTarget::StaticMemberExpression(member) if !member.optional => {
                        self.member_assignment(member, op, |this| this.expression(&node.right))?
                    }
                    _ => return Err(self.error(span, BAD_TARGET)),
                }
            }
            Expression::UpdateExpression(node) => {
                let op = match node.operator {
                    UpdateOperator::Increment => AssignOp::Add,
                    UpdateOperator::Decrement => AssignOp::Subtract,
                };
                let one = Expr {
                    pos,
                    kind: ExprKind::Number(1.0),
                };
                match &node.argument {
                    SimpleAssignmentTarget::AssignmentTargetIdentifier(target) => {
                        self.assignment(target.name.as_str(), target.span, op, one)?
                    }
                    SimpleAssignmentTarget::ComputedMemberExpression(member)
                        if !member.optional =>
                    {
                        StmtKind::AssignElement {
                            object: self.expression(&member.object)?,
                            index: self.expression(&member.expression)?,
                            op,
                            value: one,
                        }
                    }
                    SimpleAssignmentTarget::StaticMemberExpression(member) if !member.optional => {
                        self.member_assignment(member, op, |_| Ok(one))?
                    }
                    _ => return Err(self.error(span, BAD_TARGET)),
                }
            }
            // `delete record[key];` is only a statement: JS gives `true` where the
            // key was not there too, which `Map.delete` does not.
            Expression::UnaryExpression(node) if node.operator == UnaryOperator::Delete => {
                match &node.argument {
                    Expression::ComputedMemberExpression(member) if !member.optional => {
                        StmtKind::Delete {
                            object: self.expression(&member.object)?,
                            index: self.expression(&member.expression)?,
                        }
                    }
                    // `delete record.name;` is `delete record["name"];`.
                    Expression::StaticMemberExpression(member) if !member.optional => {
                        let pos = self.position(member.property.span);
                        StmtKind::Delete {
                            object: self.expression(&member.object)?,
                            index: Expr {
                                pos,
                                kind: ExprKind::String(
                                    member.property.name.encode_utf16().collect(),
                                ),
                            },
                        }
                    }
                    _ => {
                        let message = "`delete` takes a key of a record: `delete record[key];`";
                        return Err(self.error(span, message));
                    }
                }
            }
            // `void x;` and `void f();`: the operand is evaluated and dropped.
            Expression::UnaryExpression(node) if node.operator == UnaryOperator::Void => {
                match &node.argument {
                    Expression::CallExpression(_)
                    | Expression::NewExpression(_)
                    | Expression::AssignmentExpression(_)
                    | Expression::UpdateExpression(_) => return self.effect(&node.argument),
                    other => {
                        // Checked for its names, then nothing happens.
                        self.expression(other)?;
                        StmtKind::Block(Vec::new())
                    }
                }
            }
            // `a?.method();` calls it only if `a` is not `null`.
            Expression::ChainExpression(node) => StmtKind::Call(self.chain(node)?),
            // `new X();` is allowed too: its constructor may do something.
            Expression::CallExpression(_) | Expression::NewExpression(_) => {
                StmtKind::Call(self.expression(expression)?)
            }
            // `a++, b--;` is the same as the two statements, one after the other.
            Expression::SequenceExpression(node) => {
                let mut parts = Vec::new();
                for part in &node.expressions {
                    parts.push(self.effect(part)?);
                }
                StmtKind::Block(parts)
            }
            _ => {
                return Err(
                    self.error(span, "only calls and assignments can be used as statements")
                );
            }
        };
        Ok(Stmt { pos, kind })
    }

    pub(crate) fn assignment(
        &mut self,
        name: &str,
        span: Span,
        op: AssignOp,
        value: Expr,
    ) -> Lowered<StmtKind> {
        let constant = |lowerer: &Lowerer| {
            let message = format!("cannot assign to `{name}` because it is a constant");
            lowerer.error(span, message)
        };
        if let Some(global) = self.global(name) {
            let (program_name, _) = self.global_named(name).expect("it is one");
            let program_name = program_name.to_string();
            // As in JavaScript, only the file that declares it can.
            if !self.file().own.contains_key(name) {
                let message = format!("cannot assign to `{name}` because it is imported");
                return Err(self.error(span, message).with_help(
                    "only the file that declares it can: export a function there that does",
                ));
            }
            if global.constant {
                return Err(constant(self));
            }
            self.require_ready(name, global, span)?;
            return Ok(StmtKind::AssignGlobal {
                name: program_name,
                op,
                value,
            });
        }
        let binding = self.variable(name, span)?;
        if binding.is_const {
            return Err(constant(self));
        }
        self.reassigned.insert(binding.id);
        let depth = self.locate(name).map_or(0, |(depth, _)| depth);
        if self.closures.last().is_some_and(|c| depth < c.first_scope) {
            self.assigned_by_closures.insert(binding.id);
        }
        Ok(StmtKind::Assign {
            id: binding.id,
            name: name.to_string(),
            op,
            value,
        })
    }
}
