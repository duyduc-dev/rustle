//! `while` and `for` loops.

use crate::generator::Generator;
use crate::generator::{LoopLabels, NamedLoop};
use crate::names::rust_name;
use crate::statements::Jump;
use crate::statements::contains_jump;
use crate::statements::continues_in_switch;
use crate::statements::jumps_to;
use crate::walk::body_shadows;
use crate::walk::declares;
use tsrs_checker::typed::{Expr, ExprKind, Stmt};

/// What is written before the body of a loop.
pub(crate) struct LoopHeader<'a> {
    pub(crate) rebind: &'a [String],
    pub(crate) init: &'a [Stmt],
    pub(crate) condition: Option<&'a Expr>,
    pub(crate) update: Option<&'a Stmt>,
    /// `name: for (...)`
    pub(crate) label: Option<&'a str>,
}

impl Generator {
    /// Rust has no `for (init; condition; update)`, so it becomes:
    ///
    /// ```text
    /// {
    ///     init;
    ///     while condition {
    ///         body
    ///         update;
    ///     }
    /// }
    /// ```
    pub(crate) fn loop_statement(&mut self, line: usize, header: LoopHeader, body: &[Stmt]) {
        let LoopHeader {
            rebind,
            init,
            condition,
            update,
            label,
        } = header;
        // The outer braces keep the loop variable scoped to the loop.
        if !init.is_empty() {
            self.line("{");
            self.depth += 1;
            for statement in init {
                self.statement(statement);
            }
        }

        // A plain `continue` would skip what is written after the body.
        let has_tail = update.is_some() || !rebind.is_empty();
        // `break label` and `continue label` from this loop's body, even from deeper.
        let named_break = label.is_some_and(|l| jumps_to(body, l, Jump::Break));
        let named_continue = label.is_some_and(|l| jumps_to(body, l, Jump::Continue));
        let labeled_body = has_tail && (contains_jump(body, Jump::Continue) || named_continue);
        // Inside a labeled block, Rust requires `break` to name its target.
        let breaks_by_name = labeled_body && contains_jump(body, Jump::Break);
        // And so does `continue`, which a `switch` may put inside such a block.
        let continues_by_name = !labeled_body && continues_in_switch(body);
        let labeled_loop =
            breaks_by_name || continues_by_name || named_break || (named_continue && !labeled_body);
        self.loop_count += 1;
        let loop_label = format!("'loop{}", self.loop_count);
        let body_label = format!("'body{}", self.loop_count);

        // A stop in the condition belongs to the line of the loop.
        self.mark(line);

        let header = match condition {
            // `loop` tells Rust the loop only ends through `break` or `return`.
            None
            | Some(Expr {
                kind: ExprKind::Boolean(true),
                ..
            }) => "loop".to_string(),
            Some(condition) => format!("while {}", self.expression(condition)),
        };
        if labeled_loop {
            self.line(&format!("{loop_label}: {header} {{"));
        } else {
            self.line(&format!("{header} {{"));
        }
        let on_continue = if labeled_body {
            // Leaving the labeled block skips the rest of the body but still
            // runs the update that follows it.
            Some(format!("break {body_label};"))
        } else {
            continues_by_name.then(|| format!("continue {loop_label};"))
        };
        if let Some(label) = label {
            self.named.push(NamedLoop {
                label: label.to_string(),
                break_to: format!("break {loop_label};"),
                continue_to: if labeled_body {
                    format!("break {body_label};")
                } else {
                    format!("continue {loop_label};")
                },
            });
        }
        self.loops.push(LoopLabels {
            on_break: breaks_by_name.then_some(loop_label),
            on_continue,
        });
        self.depth += 1;

        if labeled_body {
            self.line(&format!("{body_label}: {{"));
            self.block(body);
            self.line("}");
        } else if update.is_some_and(|update| body_shadows(body, update))
            || rebind.iter().any(|name| declares(body, name))
        {
            // Without braces, the update would see the body's variable.
            self.line("{");
            self.block(body);
            self.line("}");
        } else {
            for statement in body {
                self.statement(statement);
            }
        }
        // As with `let` in JS, the next round gets new variables, so closures
        // made in this one keep seeing these.
        for name in rebind {
            let name = rust_name(name);
            self.line(&format!("{name} = Rc::new((*{name}).clone());"));
        }
        if let Some(update) = update {
            self.statement(update);
        }

        self.depth -= 1;
        self.loops.pop();
        if label.is_some() {
            self.named.pop();
        }
        self.line("}");

        if !init.is_empty() {
            self.depth -= 1;
            self.line("}");
        }
    }
}
