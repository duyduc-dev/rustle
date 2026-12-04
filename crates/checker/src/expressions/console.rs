//! `console.log` and the other methods of `console`.

use crate::conversions::nothing_written;
use crate::conversions::null;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::Access;
use tsrs_frontend::ast::{self, ConsoleMethod, Pos, Type};

impl Checker {
    pub(crate) fn console(
        &mut self,
        pos: Pos,
        method: ConsoleMethod,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if method == ConsoleMethod::Parse {
            return self.json_parse(pos, args, None);
        }
        let (required, most) = argument_counts(method);
        let name = format!("console.{}", method.name());
        self.argument_range(pos, &name, args.len(), required, most)?;
        // Every argument is checked before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .enumerate()
            .map(|(position, arg)| self.console_argument(method, position, arg))
            .collect();
        let args = checked.into_iter().collect::<Option<Vec<_>>>()?;
        Some(typed::Expr {
            ty: if method == ConsoleMethod::Stringify {
                Type::String
            } else {
                Type::Void
            },
            kind: typed::ExprKind::Console { method, args },
        })
    }

    fn console_argument(
        &mut self,
        method: ConsoleMethod,
        position: usize,
        arg: &ast::Expr,
    ) -> Option<typed::Expr> {
        use ConsoleMethod::*;
        match (method, position) {
            (Assert, 0) => self.condition(arg),
            // The columns to show.
            (Table, 1) => self.expect(arg, &Type::Array(Box::new(Type::String), Access::ReadOnly)),
            // How many spaces to indent by.
            (Stringify, 1) => self.expect(arg, &Type::Number),
            (Stringify, 0) => {
                let value = self.value(arg, None)?;
                self.check_json(arg.pos, &value.ty)?;
                self.console_argument_of(arg, value)
            }
            // The name of a timer or a counter.
            (Time | TimeLog | TimeEnd | Count | CountReset, 0) => self.expect(arg, &Type::String),
            // Any value can be printed. `null` is printed as such, whatever type
            // it is said to be.
            _ if let Some(written) = nothing_written(arg) => {
                Some(null(Type::Nullable(Box::new(Type::Number), written)))
            }
            _ => {
                let value = self.value(arg, None)?;
                self.console_argument_of(arg, value)
            }
        }
    }

    /// A value to print, if the console can show it.
    pub(crate) fn console_argument_of(
        &mut self,
        arg: &ast::Expr,
        value: typed::Expr,
    ) -> Option<typed::Expr> {
        let Some(kind) = self.unprintable(&value.ty, &mut Vec::new()) else {
            return Some(value);
        };
        if kind == "interface" {
            let message = "an interface that a class implements cannot be printed yet";
            return self.fail_with_help(arg.pos, message, "print its properties");
        }
        let message = format!("a `{kind}` cannot be printed yet");
        let help = if kind == "Error" {
            "print its text: `error.message`"
        } else {
            "print what it points to: `weak.deref()`"
        };
        self.fail_with_help(arg.pos, message, help)
    }
}

impl Checker {
    /// What JSON has no text for: `undefined`, which `JSON.stringify` answers with
    /// `undefined`, and functions, which it leaves out.
    pub(crate) fn check_json(&mut self, pos: Pos, ty: &Type) -> Option<()> {
        if ty.is_undefinable() {
            let message =
                "`JSON.stringify` of a value that may be `undefined` gives `undefined`, not text";
            return self.fail_with_help(pos, message, "give it a fallback with `??` first");
        }
        if matches!(ty, Type::Function { .. }) {
            return self.fail(pos, "a function cannot be turned into JSON");
        }
        Some(())
    }
}

/// How many arguments a method needs, and how many it takes at most.
fn argument_counts(method: ConsoleMethod) -> (usize, usize) {
    use ConsoleMethod::*;
    match method {
        Log | Error | Warn | Info | Debug | Trace | Dirxml | Group | GroupCollapsed | TimeLog => {
            (0, usize::MAX)
        }
        Assert => (1, usize::MAX),
        Table => (1, 2),
        Dir => (1, 1),
        Time | TimeEnd | Count | CountReset => (0, 1),
        Stringify => (1, 2),
        Parse | Clone => (1, 1),
        GroupEnd | Clear => (0, 0),
    }
}
