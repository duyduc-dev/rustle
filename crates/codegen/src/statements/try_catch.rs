//! `throw` of an error, and `try` / `catch`.
//!
//! A `try` body is a labelled block that gives `None`, or `Some(error)` when it was
//! left by an error. The `catch` then runs for the `Some`.
//!
//! ```text
//! let __caught_1: Option<Error> = '__try_1: {
//!     match f() { Ok(value) => value, Err(error) => break '__try_1 Some(error) };
//!     None
//! };
//! if let Some(e) = __caught_1 { ... }
//! ```

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::throws::diverges;
use tsrs_checker::typed::{Expr, ExprKind, Stmt};

impl Generator {
    /// Does an error that leaves this code go to the caller as an `Err`?
    pub(crate) fn passes_errors(&self) -> bool {
        self.result_function && !self.in_closure
    }

    /// A call of a function that can throw, made to do what an error does here:
    /// leave the `try` body, or the function, or stop the program.
    pub(crate) fn escaping(&mut self, call: String) -> String {
        self.need(Need::Error);
        if let Some(label) = self.tries.last() {
            return format!(
                "(match {call} {{ Ok(value) => value, Err(error) => break '__try_{label} Some(error) }})"
            );
        }
        if self.passes_errors() {
            return format!("{call}?");
        }
        self.need(Need::Rethrow);
        format!("{call}.unwrap_or_else(|error| __rethrow(&error))")
    }

    pub(crate) fn throw_error(&mut self, error: &Expr) {
        // With no `try` anywhere, nothing can catch it, and an error made on the
        // spot stops the program at once.
        if let (false, ExprKind::NewError { class, message }) = (self.uses_try, &error.kind) {
            return self.throw_statement(class, message);
        }
        let error = self.whole(error);
        self.throw_text(&error);
    }

    /// Throws the `Error` that this text makes: to the nearest `try`, or to the
    /// caller, or by stopping the program.
    fn throw_text(&mut self, error: &str) {
        self.need(Need::Error);
        if let Some(label) = self.tries.last() {
            self.line(&format!("break '__try_{label} Some({error});"));
        } else if self.passes_errors() {
            self.line(&format!("return Err({error});"));
        } else {
            self.need(Need::Rethrow);
            self.line(&format!("__rethrow(&{error});"));
        }
    }

    /// `try { body } finally { finalizer }`: the body is a block that is left with
    /// the error, if one is not caught in it; the finalizer follows, and then the
    /// error goes on. A `return` in the body runs the finalizer itself, first.
    pub(crate) fn finally_statement(&mut self, body: &[Stmt], finalizer: &[Stmt]) {
        self.need(Need::Error);
        self.try_count += 1;
        let label = self.try_count;
        self.line(&format!(
            "let __caught_{label}: Option<Error> = '__try_{label}: {{"
        ));
        self.finalizers.push((finalizer.to_vec(), self.tries.len()));
        self.tries.push(label);
        self.block(body);
        self.tries.pop();
        self.finalizers.pop();
        self.depth += 1;
        self.line("None");
        self.depth -= 1;
        self.line("};");
        // `block` indents one level more than the statement it belongs to.
        self.depth -= 1;
        self.block(finalizer);
        self.depth += 1;
        self.line(&format!("match __caught_{label} {{"));
        self.depth += 1;
        self.line("Some(error) => {");
        self.depth += 1;
        self.throw_text("error");
        self.depth -= 1;
        self.line("}");
        // Where the body never ends normally, nothing is caught here by no error.
        if diverges(body) {
            self.line("None => unreachable!(),");
        } else {
            self.line("None => {}");
        }
        self.depth -= 1;
        self.line("}");
    }

    /// The `finally` blocks around a `return`, innermost first. Each is written
    /// as if it stood outside the `try` that it belongs to.
    pub(crate) fn run_finalizers(&mut self) {
        let tries = self.tries.clone();
        let finalizers = self.finalizers.clone();
        for (index, (statements, outside)) in finalizers.iter().enumerate().rev() {
            self.tries.truncate(*outside);
            self.finalizers.truncate(index);
            self.depth -= 1;
            self.block(statements);
            self.depth += 1;
        }
        self.tries = tries;
        self.finalizers = finalizers;
    }

    pub(crate) fn try_statement(&mut self, body: &[Stmt], binding: Option<&str>, handler: &[Stmt]) {
        self.need(Need::Error);
        self.try_count += 1;
        let label = self.try_count;
        self.line(&format!(
            "let __caught_{label}: Option<Error> = '__try_{label}: {{"
        ));
        self.tries.push(label);
        self.block(body);
        self.tries.pop();
        self.depth += 1;
        self.line("None");
        self.depth -= 1;
        self.line("};");
        let name = binding.map_or_else(|| "_".to_string(), rust_name);
        self.line(&format!("match __caught_{label} {{"));
        self.depth += 1;
        self.line(&format!("Some({name}) => {{"));
        self.block(handler);
        self.line("}");
        // Where the body never ends normally, nothing is caught here by no error.
        if diverges(body) {
            self.line("None => unreachable!(),");
        } else {
            self.line("None => {}");
        }
        self.depth -= 1;
        self.line("}");
    }
}
