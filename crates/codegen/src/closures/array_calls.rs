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
        with_array: bool,
    ) -> String {
        // A map or a set passes two values, and no index.
        if method == ArrayMethod::EachEntry {
            return self.each_entry_text(object, callback);
        }
        let mut name = runtime_name(method);
        // Without a first value, the runtime starts from an item.
        if initial.is_none() {
            name = match method {
                ArrayMethod::Reduce => "reduce_first",
                ArrayMethod::ReduceRight => "reduce_right_first",
                _ => name,
            };
        }
        let Type::Function { params, .. } = &callback.ty else {
            unreachable!("the checker only accepts functions here");
        };
        let names: &[&str] = match method {
            ArrayMethod::Reduce | ArrayMethod::ReduceRight => &["__total", "__item"],
            ArrayMethod::Sort => &["__a", "__b"],
            _ => &["__item"],
        };
        // Except in `sort`, the runtime always passes an index, wanted or not.
        let indexed = method != ArrayMethod::Sort;

        // A known function can be named inside the closure. Anything else is
        // worked out once, before the first call.
        let direct = match &callback.kind {
            ExprKind::FunctionRef(function) => Some(self.function_path(function)),
            ExprKind::Variable(variable) => Some(rust_name(variable)),
            _ => None,
        };
        let closure = match (&callback.kind, &direct) {
            (ExprKind::Arrow(arrow), _) => {
                self.inline_arrow(arrow, names.len(), indexed, with_array)
            }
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
                    None if indexed => taken.push("_: i32".to_string()),
                    None => {}
                }
                let function = direct.clone().unwrap_or_else(|| "__callback".to_string());
                format!("|{}| {function}({})", taken.join(", "), passed.join(", "))
            }
        };

        // `find` in an array of `T | null` gives `null` for both a `null` item and
        // none at all.
        let finds = matches!(method, ArrayMethod::Find | ArrayMethod::FindLast);
        let flatten = finds && matches!(params[0], Type::Nullable(..));
        let suffix = if flatten { ".flatten()" } else { "" };
        let held = direct.is_none() && !matches!(callback.kind, ExprKind::Arrow(_));
        // The callback asks for the array, which is named for it to take.
        if with_array {
            let object = self.expression(object);
            let initial = match initial {
                Some(initial) => format!(", {}", self.expression(initial)),
                None => String::new(),
            };
            let indented = |text: String| text.replace('\n', "\n    ");
            return format!(
                "{{\n    let __array = {};\n    __array.{name}({closure}{}){suffix}\n}}",
                indented(object),
                indented(initial)
            );
        }
        if !held {
            let object = self.borrowed(object);
            let call = match initial {
                Some(initial) => {
                    let initial = self.expression(initial);
                    format!("{object}.{name}({closure}, {initial})")
                }
                None => format!("{object}.{name}({closure})"),
            };
            return format!("{call}{suffix}");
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
             __array.{name}({closure}{}){suffix}\n}}",
            indented(object),
            indented(callback),
            indented(initial)
        )
    }

    /// An arrow function handed straight to an array method. It only lives during
    /// the call, so it can borrow what it uses.
    pub(crate) fn inline_arrow(
        &mut self,
        arrow: &Arrow,
        fixed: usize,
        indexed: bool,
        with_array: bool,
    ) -> String {
        let mut params = self.arrow_parameters(arrow);
        if with_array {
            // The runtime passes no array: the closure takes it from `__array`.
            let array = &arrow.params[fixed + 1];
            params.pop();
            let ty = self.type_text(&array.ty);
            let mutable = if array.mutable { "mut " } else { "" };
            self.closure_preamble.push(format!(
                "let {mutable}{}: {ty} = __array.clone();",
                rust_name(&array.name)
            ));
        }
        let mut converted = None;
        match arrow.params.get(fixed) {
            None if indexed => params.push("_: i32".to_string()),
            None => {}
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

/// The method of the runtime library's `Array`.
fn runtime_name(method: ArrayMethod) -> &'static str {
    match method {
        ArrayMethod::Map => "map",
        ArrayMethod::Filter => "filter",
        ArrayMethod::ForEach => "for_each",
        ArrayMethod::Reduce => "reduce",
        ArrayMethod::ReduceRight => "reduce_right",
        ArrayMethod::FlatMap => "flat_map",
        ArrayMethod::Some => "some",
        ArrayMethod::Every => "every",
        ArrayMethod::FindIndex => "find_index",
        ArrayMethod::Find => "find",
        ArrayMethod::FindLastIndex => "find_last_index",
        ArrayMethod::FindLast => "find_last",
        ArrayMethod::Sort => "sort",
        ArrayMethod::EachEntry => unreachable!("written above"),
    }
}
