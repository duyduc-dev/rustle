//! Binary operators, `typeof` checks and template literals.

use crate::ast::BinaryOp;
use crate::ast::ExprKind;
use crate::ast::TypeTag;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, Expression};
use oxc_span::GetSpan;
use oxc_syntax::operator::{BinaryOperator, UnaryOperator};

/// For `typeof x === y`, either way around: `x` and `y`.
pub(crate) fn typeof_check<'a, 'b>(
    node: &'b js::BinaryExpression<'a>,
) -> Option<(&'b Expression<'a>, &'b Expression<'a>)> {
    if !matches!(
        node.operator,
        BinaryOperator::StrictEquality | BinaryOperator::StrictInequality
    ) {
        return None;
    }
    let operand = |side: &'b Expression<'a>| match side.without_parentheses() {
        Expression::UnaryExpression(unary) if unary.operator == UnaryOperator::Typeof => {
            Some(&unary.argument)
        }
        _ => None,
    };
    match (operand(&node.left), operand(&node.right)) {
        (Some(left), _) => Some((left, &node.right)),
        (None, Some(right)) => Some((right, &node.left)),
        (None, None) => None,
    }
}

impl Lowerer {
    pub(crate) fn binary(
        &mut self,
        op: BinaryOp,
        left: &Expression,
        right: &Expression,
    ) -> Lowered<ExprKind> {
        Ok(ExprKind::Binary {
            op,
            left: Box::new(self.expression(left)?),
            right: Box::new(self.expression(right)?),
        })
    }

    /// `typeof operand === other`
    pub(crate) fn typeof_is(
        &mut self,
        operand: &Expression,
        other: &Expression,
        negated: bool,
    ) -> Lowered<ExprKind> {
        let tag = match other.without_parentheses() {
            Expression::StringLiteral(literal) => literal.value.as_str().unwrap_or(""),
            _ => "",
        };
        let tag = match tag {
            "number" => TypeTag::Number,
            "string" => TypeTag::String,
            "boolean" => TypeTag::Boolean,
            found => {
                let error = self.error(
                    other.span(),
                    "`typeof` can only be compared with `\"number\"`, `\"string\"` or \
                     `\"boolean\"`",
                );
                return Err(match found {
                    "object" | "function" | "undefined" => {
                        error.with_help("to check for `null`, write `value === null`")
                    }
                    _ => error,
                });
            }
        };
        Ok(ExprKind::TypeofIs {
            value: Box::new(self.expression(operand)?),
            tag,
            negated,
        })
    }

    pub(crate) fn template(&mut self, node: &js::TemplateLiteral) -> Lowered<ExprKind> {
        let mut texts = Vec::new();
        for quasi in &node.quasis {
            // "Cooked" is the text with escapes such as `\n` applied.
            let Some(cooked) = quasi.value.cooked else {
                return Err(self.error(quasi.span, "invalid escape sequence"));
            };
            texts.push(cooked.encode_utf16().collect());
        }
        let mut values = Vec::new();
        for expression in &node.expressions {
            values.push(self.expression(expression)?);
        }
        Ok(ExprKind::Template { texts, values })
    }
}
