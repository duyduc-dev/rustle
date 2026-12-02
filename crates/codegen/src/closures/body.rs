//! The text of a Rust closure.

use crate::closures::arrow_key;
use crate::generator::Generator;
use crate::names::rust_name;
use tsrs_checker::typed::{Arrow, Type};

impl Generator {
    pub(crate) fn arrow_parameters(&mut self, arrow: &Arrow) -> Vec<String> {
        arrow
            .params
            .iter()
            .map(|param| {
                let mutable = if param.mutable { "mut " } else { "" };
                let ty = self.type_text(&param.ty);
                format!("{mutable}{}: {ty}", rust_name(&param.name))
            })
            .collect()
    }

    /// `|params| -> R { body }`, over several lines. The lines are indented as
    /// if the first one started at the left edge.
    ///
    /// `index` is a parameter that arrives as an `i32` but is used as a
    /// `number`, to be converted first.
    pub(crate) fn closure_text(
        &mut self,
        arrow: &Arrow,
        keyword: &str,
        params: &[String],
        index: Option<&str>,
    ) -> String {
        // The body is written like any other block, into a buffer of its own.
        let outer_out = std::mem::take(&mut self.out);
        let outer_depth = std::mem::replace(&mut self.depth, 0);
        // `break` cannot leave a closure.
        let outer_loops = std::mem::take(&mut self.loops);
        let outer_comment = self.last_comment_line;
        let outer_line = self.current_line;
        let outer_closure = self.in_closure;
        let outer_tries = std::mem::take(&mut self.tries);
        let outer_finalizers = std::mem::take(&mut self.finalizers);
        self.in_closure = true;

        let returns = match &arrow.return_type {
            Type::Void => String::new(),
            ty => format!(" -> {}", self.type_text(ty)),
        };
        self.line(&format!("{keyword}|{}|{returns} {{", params.join(", ")));
        self.depth += 1;
        if let Some(index) = index {
            self.line(&format!("let {index} = f64::from(__index);"));
        }
        for line in std::mem::take(&mut self.closure_preamble) {
            self.line(&line);
        }
        self.depth -= 1;
        self.stack_check(&arrow_key(arrow));
        self.share_parameters(&arrow.params);
        self.block(&arrow.body);
        // What follows the closure belongs to the outer statement again.
        self.mark(outer_line);
        self.line("}");

        let mut text = std::mem::replace(&mut self.out, outer_out);
        text.pop(); // the final newline
        self.depth = outer_depth;
        self.loops = outer_loops;
        self.last_comment_line = outer_comment;
        self.current_line = outer_line;
        self.in_closure = outer_closure;
        self.tries = outer_tries;
        self.finalizers = outer_finalizers;
        text
    }
}
