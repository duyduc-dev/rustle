//! `if` and `else`.

use crate::generator::Generator;
use tsrs_checker::typed::{Expr, Stmt, StmtKind};

impl Generator {
    pub(crate) fn if_chain(
        &mut self,
        condition: &Expr,
        then_body: &[Stmt],
        else_body: Option<&[Stmt]>,
    ) {
        let condition = self.expression(condition);
        self.line(&format!("if {condition} {{"));
        self.block(then_body);
        let mut rest = else_body;
        while let Some(body) = rest {
            // An `else` holding only another `if` is written as `else if`.
            if let [
                Stmt {
                    line,
                    kind:
                        StmtKind::If {
                            condition,
                            then_body,
                            else_body,
                        },
                },
            ] = body
            {
                self.mark(*line);
                let condition = self.expression(condition);
                self.line(&format!("}} else if {condition} {{"));
                self.block(then_body);
                rest = else_body.as_deref();
            } else {
                self.line("} else {");
                self.block(body);
                rest = None;
            }
        }
        self.line("}");
    }
}
