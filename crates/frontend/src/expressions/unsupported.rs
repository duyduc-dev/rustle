//! The errors for expressions that tsrs does not support.

use crate::diagnostic::Diagnostic;
use crate::lower::Lowerer;
use oxc_ast::ast::Expression;
use oxc_span::GetSpan;

impl Lowerer {
    pub(crate) fn unsupported(&self, expression: &Expression) -> Diagnostic {
        let span = expression.span();
        let message = match expression {
            Expression::AssignmentExpression(_) | Expression::UpdateExpression(_) => {
                "assignments, `++` and `--` can only be used as statements"
            }
            Expression::TaggedTemplateExpression(_) => "tagged templates are not supported",
            Expression::BigIntLiteral(_) => "`bigint` is not supported",
            Expression::FunctionExpression(_) => {
                "`function` expressions are not supported: use an arrow function"
            }
            Expression::TSTypeAssertion(_) => "write a type assertion as `value as T`",
            Expression::TSInstantiationExpression(node)
                if matches!(&node.expression, Expression::Identifier(id)
                    if self.function_named(&id.name).is_some_and(|name| self.generic_functions.contains(&name))) =>
            {
                let Expression::Identifier(id) = &node.expression else {
                    unreachable!("just checked")
                };
                return self.error(
                    span,
                    format!(
                        "a generic function must be called: `{}` has type parameters",
                        id.name
                    ),
                );
            }
            Expression::SequenceExpression(_) => {
                "the comma operator gives no value yet: write the parts as statements"
            }
            _ => "this expression is not supported",
        };
        self.error(span, message)
    }
}
