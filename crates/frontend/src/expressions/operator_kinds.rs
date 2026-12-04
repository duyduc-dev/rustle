//! Which operator is written, and refusing those not supported.

use crate::ast::{BinaryOp, Expr, ExprKind, TypeKind, UnaryOp};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast as js;
use oxc_syntax::operator::{BinaryOperator, LogicalOperator, UnaryOperator};

impl Lowerer {
    /// The class after `instanceof`: an error class, or a class of the program by
    /// its name in the program (a class that others extend: its interface).
    fn instance_class(&self, right: &js::Expression, span: oxc_span::Span) -> Lowered<String> {
        if let js::Expression::Identifier(id) = right {
            let written = id.name.as_str();
            if crate::types::ERRORS.contains(&written) && !self.has_type(written) {
                return Ok(written.to_string());
            }
            if self.find(written).is_none() {
                match self.named_object(written) {
                    Some((name, TypeKind::Class)) => return Ok(name.to_string()),
                    Some((name, TypeKind::Interface)) if self.bases.contains(name) => {
                        return Ok(name.to_string());
                    }
                    Some((_, TypeKind::Interface)) => {
                        let message =
                            format!("`{written}` is an interface: `instanceof` needs a class");
                        return Err(self.error(span, message));
                    }
                    None => {}
                }
            }
        }
        let message = "`instanceof` only works with a class of the program, `Error` or one of its built-in kinds (`RangeError`, `TypeError`, `SyntaxError`, ...)";
        Err(self.error(span, message))
    }

    pub(crate) fn unary(&mut self, node: &js::UnaryExpression) -> Lowered<ExprKind> {
        let span = node.span;
        let op = match node.operator {
            UnaryOperator::Typeof => {
                return Err(self.error(
                    span,
                    "`typeof` can only be used in a check such as \
                     `typeof value === \"string\"`",
                ));
            }
            // `+x` is `Number(x)`.
            UnaryOperator::UnaryPlus => {
                return Ok(ExprKind::NumberOp {
                    func: crate::ast::NumberFn::Convert,
                    args: vec![self.expression(&node.argument)?],
                });
            }
            UnaryOperator::UnaryNegation => UnaryOp::Negate,
            UnaryOperator::LogicalNot => UnaryOp::Not,
            UnaryOperator::BitwiseNot => UnaryOp::BitNot,
            UnaryOperator::Delete => {
                let message =
                    "`delete` can only be used as a statement, as in `delete record[key];`";
                return Err(self.error(span, message));
            }
            other => {
                return Err(self.error(
                    span,
                    format!("operator `{}` is not supported", other.as_str()),
                ));
            }
        };
        Ok(ExprKind::Unary {
            op,
            operand: Box::new(self.expression(&node.argument)?),
        })
    }

    pub(crate) fn binary_expression(&mut self, node: &js::BinaryExpression) -> Lowered<ExprKind> {
        let span = node.span;
        if node.operator == BinaryOperator::Exponential {
            return self.power(node);
        }
        if node.operator == BinaryOperator::Instanceof {
            let class = self.instance_class(node.right.without_parentheses(), span)?;
            return Ok(ExprKind::InstanceOf {
                value: Box::new(self.expression(&node.left)?),
                class,
            });
        }
        if node.operator == BinaryOperator::In {
            return Ok(ExprKind::In {
                key: Box::new(self.expression(&node.left)?),
                object: Box::new(self.expression(&node.right)?),
            });
        }
        let op = match node.operator {
            BinaryOperator::Addition => BinaryOp::Add,
            BinaryOperator::Subtraction => BinaryOp::Subtract,
            BinaryOperator::Multiplication => BinaryOp::Multiply,
            BinaryOperator::Division => BinaryOp::Divide,
            BinaryOperator::Remainder => BinaryOp::Remainder,
            BinaryOperator::StrictEquality => BinaryOp::Equal,
            BinaryOperator::StrictInequality => BinaryOp::NotEqual,
            BinaryOperator::LessThan => BinaryOp::Less,
            BinaryOperator::LessEqualThan => BinaryOp::LessEqual,
            BinaryOperator::GreaterThan => BinaryOp::Greater,
            BinaryOperator::GreaterEqualThan => BinaryOp::GreaterEqual,
            BinaryOperator::BitwiseAnd => BinaryOp::BitAnd,
            BinaryOperator::BitwiseOR => BinaryOp::BitOr,
            BinaryOperator::BitwiseXOR => BinaryOp::BitXor,
            BinaryOperator::ShiftLeft => BinaryOp::ShiftLeft,
            BinaryOperator::ShiftRight => BinaryOp::ShiftRight,
            BinaryOperator::ShiftRightZeroFill => BinaryOp::ShiftRightUnsigned,
            BinaryOperator::Equality | BinaryOperator::Inequality => {
                return self.loose_equality(node);
            }
            other => {
                return Err(self.error(
                    span,
                    format!("operator `{}` is not supported yet", other.as_str()),
                ));
            }
        };
        self.binary(op, &node.left, &node.right)
    }

    /// `&&`, `||` and `??`.
    pub(crate) fn logical(&mut self, node: &js::LogicalExpression) -> Lowered<ExprKind> {
        let op = match node.operator {
            LogicalOperator::And => BinaryOp::And,
            LogicalOperator::Or => BinaryOp::Or,
            LogicalOperator::Coalesce => {
                return Ok(ExprKind::Coalesce {
                    left: Box::new(self.expression(&node.left)?),
                    right: Box::new(self.expression(&node.right)?),
                });
            }
        };
        self.binary(op, &node.left, &node.right)
    }
}

impl Lowerer {
    /// `x == null` and `x != null`, which JS answers for `null` and `undefined`
    /// alike. Against anything else `==` converts its sides, which tsrs does not.
    fn loose_equality(&mut self, node: &js::BinaryExpression) -> Lowered<ExprKind> {
        let equal = node.operator == BinaryOperator::Equality;
        let left = self.expression(&node.left)?;
        let right = self.expression(&node.right)?;
        let nothing = |expr: &Expr| matches!(expr.kind, ExprKind::Null | ExprKind::Undefined);
        let op = if equal {
            BinaryOp::Equal
        } else {
            BinaryOp::NotEqual
        };
        let other = match (nothing(&left), nothing(&right)) {
            (false, false) => {
                let message = if equal {
                    "use `===` instead of `==`"
                } else {
                    "use `!==` instead of `!=`"
                };
                return Err(self.error(node.span, message));
            }
            // Both are written: the checker says that it is always the same.
            (true, true) => {
                return Ok(ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                });
            }
            (true, false) => right,
            (false, true) => left,
        };
        let either = Expr {
            pos: other.pos,
            kind: ExprKind::NullOrUndefined,
        };
        Ok(ExprKind::Binary {
            op,
            left: Box::new(other),
            right: Box::new(either),
        })
    }
}
