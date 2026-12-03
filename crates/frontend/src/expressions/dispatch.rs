//! Lowers one expression, handing each kind to its own method.

use crate::ast::{Expr, ExprKind};
use crate::expressions::typeof_check;
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::Expression;
use oxc_span::GetSpan;
use oxc_syntax::operator::BinaryOperator;

impl Lowerer {
    pub(crate) fn expression(&mut self, expression: &Expression) -> Lowered<Expr> {
        let span = expression.span();
        // The part of a chain before `?.` has been lowered already.
        if let Some(kind) = self.substitute(span) {
            return Ok(Expr {
                pos: self.position(span),
                kind,
            });
        }
        let kind = match expression {
            Expression::ParenthesizedExpression(node) => {
                return self.expression(&node.expression);
            }
            Expression::NumericLiteral(node) => ExprKind::Number(node.value),
            Expression::BooleanLiteral(node) => ExprKind::Boolean(node.value),
            Expression::NullLiteral(_) => ExprKind::Null,
            Expression::AssignmentExpression(_) | Expression::UpdateExpression(_) => {
                self.effect_value(expression)?
            }
            Expression::RegExpLiteral(node) => self.regexp_literal(node),
            Expression::StringLiteral(node) => {
                ExprKind::String(node.value.encode_utf16().collect())
            }
            Expression::TemplateLiteral(node) => self.template(node)?,
            Expression::Identifier(node) => self.identifier(expression, node)?,
            Expression::ThisExpression(_) => self.this(span)?,
            Expression::ArrowFunctionExpression(node) => self.arrow(node)?,
            Expression::UnaryExpression(node) => self.unary(node)?,
            Expression::BinaryExpression(node) if typeof_check(node).is_some() => {
                let (operand, other) = typeof_check(node).expect("just checked");
                self.typeof_is(
                    operand,
                    other,
                    node.operator == BinaryOperator::StrictInequality,
                )?
            }
            Expression::BinaryExpression(node) => self.binary_expression(node)?,
            Expression::LogicalExpression(node) => self.logical(node)?,
            Expression::ConditionalExpression(node) => self.conditional(node)?,
            Expression::CallExpression(node) => self.call(node)?,
            Expression::ArrayExpression(node) => self.array_literal(node)?,
            Expression::ObjectExpression(node) => self.object_literal(node)?,
            Expression::NewExpression(node) => self.new_expression(node)?,
            Expression::StaticMemberExpression(node) => self.member(node)?,
            Expression::ComputedMemberExpression(node) => self.index(node)?,
            Expression::ChainExpression(node) => return self.chain(node),
            Expression::TSNonNullExpression(node) => {
                ExprKind::Present(Box::new(self.expression(&node.expression)?))
            }
            Expression::TSAsExpression(node) => self.assertion(node)?,
            Expression::TSSatisfiesExpression(node) => self.satisfaction(node)?,
            other => return Err(self.unsupported(other)),
        };
        Ok(Expr {
            pos: self.position(span),
            kind,
        })
    }
}
