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
            Expression::ChainExpression(_) => {
                return self
                    .error(
                        span,
                        "`?.` cannot be used here, since it may give `undefined`",
                    )
                    .with_help("use it before `??`, beside `===`, or as a statement");
            }
            Expression::TaggedTemplateExpression(_) => "tagged templates are not supported",
            Expression::BigIntLiteral(_) => "`bigint` is not supported",
            Expression::FunctionExpression(_) => {
                "`function` expressions are not supported: use an arrow function"
            }
            Expression::TSAsExpression(_) | Expression::TSTypeAssertion(_) => {
                "type assertions are not supported"
            }
            Expression::TSNonNullExpression(_) => "the `!` operator is not supported yet",
            _ => "this expression is not supported",
        };
        self.error(span, message)
    }
}
