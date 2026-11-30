//! Lowers one expression.

use crate::ast::BinaryOp;
use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::ast::UnaryOp;
use crate::expressions::typeof_check;
use crate::lower::BUILTINS;
use crate::lower::DOCUMENT_HELP;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::Expression;
use oxc_span::GetSpan;
use oxc_syntax::operator::{BinaryOperator, LogicalOperator, UnaryOperator};

impl Lowerer {
    pub(crate) fn expression(&mut self, expression: &Expression) -> Lowered<Expr> {
        let span = expression.span();
        let kind = match expression {
            Expression::ParenthesizedExpression(node) => {
                return self.expression(&node.expression);
            }
            Expression::NumericLiteral(node) => ExprKind::Number(node.value),
            Expression::BooleanLiteral(node) => ExprKind::Boolean(node.value),
            Expression::NullLiteral(_) => ExprKind::Null,
            Expression::Identifier(node) => {
                if node.name == "undefined" && self.find("undefined").is_none() {
                    return Err(self.error(span, "`undefined` is not supported: use `null`"));
                }
                let name = node.name.as_str();
                if self.is_document(expression) {
                    return Err(self
                        .error(span, "`document` cannot be used as a value")
                        .with_help(DOCUMENT_HELP));
                }
                if self.find(name).is_none() && self.function_names.contains(name) {
                    if BUILTINS.contains(&name) {
                        return Err(self.error(span, format!("`{name}` can only be called")));
                    }
                    ExprKind::FunctionValue(name.to_string())
                } else {
                    let binding = self.variable(name, node.span)?;
                    ExprKind::Variable {
                        id: binding.id,
                        name: node.name.to_string(),
                    }
                }
            }
            Expression::ArrowFunctionExpression(node) => self.arrow(node)?,
            Expression::UnaryExpression(node) => {
                let op = match node.operator {
                    UnaryOperator::Typeof => {
                        return Err(self.error(
                            span,
                            "`typeof` can only be used in a check such as \
                             `typeof value === \"string\"`",
                        ));
                    }
                    UnaryOperator::UnaryNegation => UnaryOp::Negate,
                    UnaryOperator::LogicalNot => UnaryOp::Not,
                    other => {
                        return Err(self.error(
                            span,
                            format!("operator `{}` is not supported", other.as_str()),
                        ));
                    }
                };
                ExprKind::Unary {
                    op,
                    operand: Box::new(self.expression(&node.argument)?),
                }
            }
            Expression::BinaryExpression(node) if typeof_check(node).is_some() => {
                let (operand, other) = typeof_check(node).expect("just checked");
                self.typeof_is(
                    operand,
                    other,
                    node.operator == BinaryOperator::StrictInequality,
                )?
            }
            Expression::BinaryExpression(node) => {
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
                    BinaryOperator::Equality => {
                        return Err(self.error(span, "use `===` instead of `==`"));
                    }
                    BinaryOperator::Inequality => {
                        return Err(self.error(span, "use `!==` instead of `!=`"));
                    }
                    other => {
                        return Err(self.error(
                            span,
                            format!("operator `{}` is not supported yet", other.as_str()),
                        ));
                    }
                };
                self.binary(op, &node.left, &node.right)?
            }
            Expression::LogicalExpression(node) => {
                let op = match node.operator {
                    LogicalOperator::And => BinaryOp::And,
                    LogicalOperator::Or => BinaryOp::Or,
                    LogicalOperator::Coalesce => {
                        return Ok(Expr {
                            pos: self.position(span),
                            kind: ExprKind::Coalesce {
                                left: Box::new(self.expression(&node.left)?),
                                right: Box::new(self.expression(&node.right)?),
                            },
                        });
                    }
                };
                self.binary(op, &node.left, &node.right)?
            }
            Expression::CallExpression(node) => self.call(node)?,
            Expression::StringLiteral(node) => {
                ExprKind::String(node.value.encode_utf16().collect())
            }
            Expression::TemplateLiteral(node) => self.template(node)?,
            Expression::ArrayExpression(node) => {
                let mut elements = Vec::new();
                for element in &node.elements {
                    let Some(expression) = element.as_expression() else {
                        return Err(self.error(
                            element.span(),
                            "spread `...` and empty slots are not supported in arrays",
                        ));
                    };
                    elements.push(self.expression(expression)?);
                }
                ExprKind::Array(elements)
            }
            Expression::StaticMemberExpression(node) => {
                let property = node.property.name.as_str();
                if node.optional {
                    return Err(self.error(span, "optional chaining `?.` is not supported"));
                }
                if self.is_document(&node.object) {
                    return Err(self
                        .error(span, format!("`document.{property}` is not supported"))
                        .with_help(DOCUMENT_HELP));
                }
                self.check_known_object(&node.object, property)?;
                ExprKind::Member {
                    object: Box::new(self.expression(&node.object)?),
                    property: property.to_string(),
                }
            }
            Expression::ThisExpression(_) => {
                if !self.in_class {
                    return Err(
                        self.error(span, "`this` can only be used in a method or constructor")
                    );
                }
                for closure in &mut self.closures {
                    closure.uses_this = true;
                }
                ExprKind::This
            }
            Expression::ObjectExpression(node) => self.object_literal(node)?,
            Expression::NewExpression(node) => self.new_expression(node)?,
            Expression::ComputedMemberExpression(node) => {
                if node.optional {
                    return Err(self.error(span, "optional chaining `?.` is not supported"));
                }
                ExprKind::Index {
                    object: Box::new(self.expression(&node.object)?),
                    index: Box::new(self.expression(&node.expression)?),
                }
            }
            other => {
                let message = match other {
                    Expression::AssignmentExpression(_) | Expression::UpdateExpression(_) => {
                        "assignments, `++` and `--` can only be used as statements"
                    }
                    Expression::ChainExpression(_) => {
                        return Err(self
                            .error(span, "optional chaining `?.` is not supported")
                            .with_help("check for `null` with `!== null`, or use `??`"));
                    }
                    Expression::TaggedTemplateExpression(_) => "tagged templates are not supported",
                    Expression::BigIntLiteral(_) => "`bigint` is not supported",
                    Expression::ConditionalExpression(_) => {
                        "the `? :` operator is not supported yet"
                    }
                    Expression::FunctionExpression(_) => {
                        "`function` expressions are not supported: use an arrow function"
                    }
                    Expression::TSAsExpression(_) | Expression::TSTypeAssertion(_) => {
                        "type assertions are not supported"
                    }
                    Expression::TSNonNullExpression(_) => "the `!` operator is not supported yet",
                    _ => "this expression is not supported",
                };
                return Err(self.error(span, message));
            }
        };
        Ok(Expr {
            pos: self.position(span),
            kind,
        })
    }
}
