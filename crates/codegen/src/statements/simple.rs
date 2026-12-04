//! Calls, `break`, `continue` and `return`.

use crate::generator::Generator;
use crate::needs::Need;
use crate::statements::Jump;
use tsrs_checker::typed::{Expr, ExprKind};

impl Generator {
    /// A call whose result is not used.
    pub(crate) fn call_statement(&mut self, call: &Expr) {
        let call = match &call.kind {
            // Popping an empty array is fine if the result is not used.
            ExprKind::Pop(array) => format!("{}.remove_last()", self.borrowed(array)),
            ExprKind::Shift(array) => format!("{}.remove_first()", self.borrowed(array)),
            _ => self.expression(call),
        };
        if call.starts_with("if ") {
            self.line(&call);
        } else if call.starts_with('{') {
            // A statement starting with `{` would be read as a block.
            self.line(&format!("let _ = {call};"));
        } else {
            self.line(&format!("{call};"));
        }
    }

    pub(crate) fn break_statement(&mut self) {
        let label = self.loops.last().and_then(|l| l.on_break.clone());
        match label {
            Some(label) => self.line(&format!("break {label};")),
            None => self.line("break;"),
        }
    }

    pub(crate) fn continue_statement(&mut self) {
        let label = self.loops.last().and_then(|l| l.on_continue.clone());
        match label {
            Some(statement) => self.line(&statement),
            None => self.line("continue;"),
        }
    }

    /// `break label;` and `continue label;`
    pub(crate) fn jump_to(&mut self, label: &str, jump: Jump) {
        let target = self
            .named
            .iter()
            .rev()
            .find(|named| named.label == label)
            .expect("the frontend checked the label");
        let statement = match jump {
            Jump::Break => target.break_to.clone(),
            Jump::Continue => target.continue_to.clone(),
        };
        self.line(&statement);
    }

    pub(crate) fn return_statement(&mut self, value: Option<&Expr>) {
        // What is returned is worked out before the `finally` blocks run.
        if !self.finalizers.is_empty() {
            self.line("{");
            self.depth += 1;
            let held = value.map(|value| {
                let text = self.whole(value);
                let ty = self.type_text(&value.ty);
                self.line(&format!("let __ret: {ty} = {text};"));
            });
            self.run_finalizers();
            match (held, self.passes_errors()) {
                (Some(()), true) => self.line("return Ok(__ret);"),
                (Some(()), false) => self.line("return __ret;"),
                (None, true) => self.line("return Ok(());"),
                (None, false) => self.line("return;"),
            }
            self.depth -= 1;
            self.line("}");
            return;
        }
        match value {
            // The last line of a constructor hands over the new object.
            Some(Expr {
                kind: ExprKind::This,
                ..
            }) if self.in_constructor && !self.in_closure => {
                if self.passes_errors() {
                    self.line("return Ok(this);");
                } else {
                    self.line("return this;");
                }
            }
            Some(value) => {
                let value = self.whole(value);
                if self.passes_errors() {
                    self.line(&format!("return Ok({value});"));
                } else {
                    self.line(&format!("return {value};"));
                }
            }
            None if self.passes_errors() => self.line("return Ok(());"),
            None => self.line("return;"),
        }
    }

    pub(crate) fn throw_statement(&mut self, error: &str, message: &Expr) {
        self.need(Need::Throw);
        self.need(Need::Str);
        let message = self.lent(message);
        self.line(&format!("__throw({error:?}, {message});"));
    }
}
