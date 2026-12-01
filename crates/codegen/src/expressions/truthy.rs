//! A value used as a condition: JavaScript's idea of what counts as true.

use crate::generator::Generator;
use crate::needs::Need;
use tsrs_checker::typed::{Expr, ExprKind, Type};

impl Generator {
    pub(crate) fn truthy(&mut self, value: &Expr) -> String {
        self.need(Need::Parens);
        let text = self.borrowed(value);
        match &value.ty {
            // `abs` is not above zero for `0`, `-0` and `NaN`, which are false.
            Type::Number => format!("(f64::abs({text}) > 0.0)"),
            Type::I32 => format!("(({text}) != 0)"),
            Type::String | Type::Text(_) => format!("(({text}).length() != 0)"),
            Type::Boolean => text,
            Type::Nullable(inner, _) => match &**inner {
                Type::Boolean => format!("(({text}) == Some(true))"),
                Type::Number => {
                    format!("({text}).is_some_and(|__v: f64| f64::abs(__v) > 0.0)")
                }
                Type::I32 => format!("({text}).is_some_and(|__v: i32| __v != 0)"),
                Type::String | Type::Text(_) => {
                    format!("({text}).as_ref().is_some_and(|__v| __v.length() != 0)")
                }
                // An object, if there is one, counts.
                _ => format!("({text}).is_some()"),
            },
            // Every object counts, but what makes it still has to run.
            _ if matches!(value.kind, ExprKind::Variable(_) | ExprKind::This) => "true".to_string(),
            _ => format!("{{ let _ = &({text}); true }}"),
        }
    }
}
