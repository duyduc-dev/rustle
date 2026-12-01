//! The arguments of a call.

use crate::ast::{Expr, ExprKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast as js;
use oxc_span::GetSpan;

impl Lowerer {
    pub(crate) fn arguments(&mut self, arguments: &[js::Argument]) -> Lowered<Vec<Expr>> {
        // Every call of the program's own code passes through here.
        self.initializer_calls = true;
        let mut args = Vec::new();
        for argument in arguments {
            let Some(expression) = argument.as_expression() else {
                return Err(self.error(argument.span(), "spread arguments are not supported"));
            };
            args.push(self.expression(expression)?);
        }
        Ok(args)
    }

    /// The arguments of a call of the program's own code, or of `push` and
    /// `unshift`, which may spread a list, as in `a.push(...b)`. The checker
    /// refuses a spread where the callee takes none.
    pub(crate) fn spreadable(&mut self, arguments: &[js::Argument]) -> Lowered<Vec<Expr>> {
        self.initializer_calls = true;
        let mut items = Vec::new();
        for argument in arguments {
            items.push(match argument {
                js::Argument::SpreadElement(spread) => {
                    let pos = self.position(spread.span);
                    let source = Box::new(self.expression(&spread.argument)?);
                    Expr {
                        pos,
                        kind: ExprKind::Spread(source),
                    }
                }
                other => self.expression(other.to_expression())?,
            });
        }
        Ok(items)
    }
}
