//! `i++`, `a = b` and the like used as a value: a Rust block that does the
//! assignment and then gives the value.
//!
//! ```text
//! { let __old = i; i += 1.0; __old }      // i++
//! { i += 1.0; i }                         // ++i
//! ```

use crate::generator::Generator;
use tsrs_checker::typed::{Expr, Stmt};

impl Generator {
    pub(crate) fn effect_text(&mut self, effect: &Stmt, read: &Expr, before: bool) -> String {
        let value = self.expression(read);
        let statement = self.statement_text(effect);
        if before {
            format!("{{ let __old = {value}; {statement} __old }}")
        } else {
            format!("{{ {statement} {value} }}")
        }
    }

    /// The Rust of one statement, on a line of its own, written into a buffer.
    fn statement_text(&mut self, statement: &Stmt) -> String {
        let outer_out = std::mem::take(&mut self.out);
        let outer_depth = std::mem::replace(&mut self.depth, 0);
        let outer_comment = self.last_comment_line;
        let outer_line = self.current_line;
        // The comment of its line is already there, in front of the statement
        // that this belongs to.
        self.last_comment_line = statement.line;
        self.statement(statement);
        self.mark(outer_line);
        let text = std::mem::replace(&mut self.out, outer_out);
        self.depth = outer_depth;
        self.last_comment_line = outer_comment;
        self.current_line = outer_line;
        text.trim().replace('\n', " ") + " "
    }
}
