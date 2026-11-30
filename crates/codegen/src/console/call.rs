//! A call of `console.log`.

use crate::generator::Generator;
use tsrs_checker::typed::{Expr, ExprKind, Type};

impl Generator {
    pub(crate) fn log_text(&mut self, args: &[Expr]) -> String {
        self.uses_console = true;
        let values: Vec<String> = args
            .iter()
            .map(|arg| match arg.kind {
                // `None` alone would not say what it is an `Option` of.
                ExprKind::Null => "&__console::Null".to_string(),
                _ => {
                    self.note_logged(&arg.ty);
                    if matches!(
                        arg.kind,
                        ExprKind::Arrow(_) | ExprKind::FunctionRef(_) | ExprKind::Wrap(_)
                    ) {
                        // A new function must say which function type it is.
                        format!("&({})", self.array_item(arg))
                    } else {
                        // Printing only reads.
                        self.lent(arg)
                    }
                }
            })
            .collect();
        format!("__console::log(&[{}])", values.join(", "))
    }

    /// Records the function types a printed value may lead to: each needs to be
    /// told how it is printed.
    pub(crate) fn note_logged(&mut self, ty: &Type) {
        match ty {
            Type::Function { .. } => {
                let text = self.type_text(ty);
                self.logged_functions.insert(text);
            }
            Type::Array(inner) | Type::Nullable(inner) => self.note_logged(inner),
            _ => {}
        }
    }
}
