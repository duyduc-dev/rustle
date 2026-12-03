//! A call of a method of `console`.

use crate::generator::Generator;
use crate::needs::Need;
use tsrs_checker::typed::{ConsoleMethod, Expr, ExprKind, Type};

impl Generator {
    pub(crate) fn console_text(
        &mut self,
        method: ConsoleMethod,
        args: &[Expr],
        ty: &Type,
    ) -> String {
        self.need(Need::Console);
        match (method, args) {
            // `assert` is told its condition by itself.
            (ConsoleMethod::Assert, [condition, rest @ ..]) => {
                let condition = self.whole(condition);
                format!("__console::assert({condition}, &[{}])", self.printed(rest))
            }
            // The columns have a parameter of their own, so that Rust knows the
            // type of an empty list.
            (ConsoleMethod::Table, [data, columns]) => {
                let data = self.printed(std::slice::from_ref(data));
                format!("__console::table({data}, {})", self.lent(columns))
            }
            // The text of a copy of the value, made by JavaScript's `JSON`.
            (ConsoleMethod::Stringify, [value]) => {
                format!(
                    "__console::stringify({})",
                    self.printed(std::slice::from_ref(value))
                )
            }
            (ConsoleMethod::Stringify, [value, indent]) => {
                let value = self.printed(std::slice::from_ref(value));
                format!(
                    "__console::stringify_indented({value}, {})",
                    self.whole(indent)
                )
            }
            // The host reads the text, and the result is checked against the type
            // that is wanted. It can fail, as a call of a function that throws can.
            (ConsoleMethod::Parse, [text]) => {
                self.json_targets.push(ty.clone());
                let target = self.type_text(ty);
                let call = match self.json_check(ty) {
                    Some(check) => format!(
                        "__console::parse_checked::<{target}>({}, {check})",
                        self.lent(text)
                    ),
                    None => format!("__console::parse::<{target}>({})", self.lent(text)),
                };
                self.escaping(call)
            }
            // The runtime's `Method` has variants of the same names.
            _ => format!(
                "__console::call(__console::Method::{method:?}, &[{}])",
                self.printed(args)
            ),
        }
    }

    /// References to the values to print.
    fn printed(&mut self, args: &[Expr]) -> String {
        let values: Vec<String> = args
            .iter()
            .map(|arg| match arg.kind {
                // `None` alone would not say what it is an `Option` of.
                ExprKind::Null if arg.ty.is_undefinable() => "&__console::Undefined".to_string(),
                ExprKind::Null => "&__console::Null".to_string(),
                // Nor would it say whether it is `null` or `undefined`.
                _ if arg.ty.is_undefinable() => {
                    self.note_logged(&arg.ty);
                    format!("&__console::OrUndefined({})", self.whole(arg))
                }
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
        values.join(", ")
    }

    /// Records the function types a printed value may lead to: each needs to be
    /// told how it is printed.
    pub(crate) fn note_logged(&mut self, ty: &Type) {
        match ty {
            Type::Function { .. } => {
                let text = self.type_text(ty);
                self.logged_functions.insert(text);
            }
            Type::Array(inner, _) | Type::Nullable(inner, _) | Type::Set(inner) => {
                self.note_logged(inner);
            }
            Type::Map(_, value) | Type::Record(value, _) => self.note_logged(value),
            Type::Tuple(items) => {
                for item in items {
                    self.note_logged(item);
                }
            }
            _ => {}
        }
    }
}
