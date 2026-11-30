//! Array methods with callbacks.

use crate::generator::Generator;
use crate::names::rust_name;
use tsrs_checker::typed::{ArrayMethod, Arrow, Expr, ExprKind, Type};

impl Generator {
    /// `array.map(callback)` and the like.
    pub(crate) fn array_call(
        &mut self,
        object: &Expr,
        method: ArrayMethod,
        callback: &Expr,
        index: Option<&Type>,
        initial: Option<&Expr>,
    ) -> String {
        let name = match method {
            ArrayMethod::Map => "map",
            ArrayMethod::Filter => "filter",
            ArrayMethod::ForEach => "for_each",
            ArrayMethod::Reduce => "reduce",
            ArrayMethod::Some => "some",
            ArrayMethod::Every => "every",
            ArrayMethod::FindIndex => "find_index",
        };
        let Type::Function { params, .. } = &callback.ty else {
            unreachable!("the checker only accepts functions here");
        };
        // The runtime always passes an index, wanted or not.
        let names: &[&str] = match method {
            ArrayMethod::Reduce => &["__total", "__item"],
            _ => &["__item"],
        };

        // A known function can be named inside the closure. Anything else is
        // worked out once, before the first call.
        let direct = match &callback.kind {
            ExprKind::FunctionRef(function) => Some(rust_name(function)),
            ExprKind::Variable(variable) => Some(rust_name(variable)),
            _ => None,
        };
        let closure = match (&callback.kind, &direct) {
            (ExprKind::Arrow(arrow), _) => self.inline_arrow(arrow, names.len()),
            (_, direct) => {
                let mut taken = Vec::new();
                let mut passed = Vec::new();
                for (name, ty) in names.iter().zip(params) {
                    let ty = self.type_text(ty);
                    taken.push(format!("{name}: {ty}"));
                    passed.push(name.to_string());
                }
                match index {
                    Some(ty) => {
                        taken.push("__index: i32".to_string());
                        passed.push(match ty {
                            Type::Number => "f64::from(__index)".to_string(),
                            _ => "__index".to_string(),
                        });
                    }
                    None => taken.push("_: i32".to_string()),
                }
                let function = direct.clone().unwrap_or_else(|| "__callback".to_string());
                format!("|{}| {function}({})", taken.join(", "), passed.join(", "))
            }
        };

        let held = direct.is_none() && !matches!(callback.kind, ExprKind::Arrow(_));
        if !held {
            let object = self.borrowed(object);
            return match initial {
                Some(initial) => {
                    let initial = self.expression(initial);
                    format!("{object}.{name}({closure}, {initial})")
                }
                None => format!("{object}.{name}({closure})"),
            };
        }
        // In the order JS evaluates them: the array, then the function.
        let object = self.expression(object);
        let callback = self.expression(callback);
        let initial = match initial {
            Some(initial) => format!(", {}", self.expression(initial)),
            None => String::new(),
        };
        let indented = |text: String| text.replace('\n', "\n    ");
        format!(
            "{{\n    let __array = {};\n    let __callback = {};\n    \
             __array.{name}({closure}{})\n}}",
            indented(object),
            indented(callback),
            indented(initial)
        )
    }

    /// An arrow function handed straight to an array method. It only lives during
    /// the call, so it can borrow what it uses.
    pub(crate) fn inline_arrow(&mut self, arrow: &Arrow, fixed: usize) -> String {
        let mut params = self.arrow_parameters(arrow);
        let mut converted = None;
        match arrow.params.get(fixed) {
            None => params.push("_: i32".to_string()),
            Some(index) if index.ty == Type::Number => {
                let mutable = if index.mutable { "mut " } else { "" };
                converted = Some(format!("{mutable}{}: f64", rust_name(&index.name)));
                params[fixed] = "__index: i32".to_string();
            }
            Some(_) => {}
        }
        self.closure_text(arrow, "", &params, converted.as_deref())
    }
}
