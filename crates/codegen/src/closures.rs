//! Closures. A stored arrow function becomes `Rc<dyn Fn(..)>`: a shared handle to
//! "some function with this signature". An arrow function written straight into
//! `map` and friends needs no handle, so it stays an ordinary Rust closure, which
//! the compiler can build into the loop.

use tsrs_checker::typed::{ArrayMethod, Arrow, Expr, ExprKind, Type};

use crate::recursion::holds_functions;
use crate::{Generator, is_copy, rust_name};

/// The stack check analysis knows each arrow function by this name.
pub(crate) fn arrow_key(arrow: &Arrow) -> String {
    format!("arrow#{}", arrow.id)
}

impl Generator {
    /// An arrow function used as a value.
    pub(crate) fn stored_arrow(&mut self, arrow: &Arrow) -> String {
        self.uses_rc = true;
        // A `move` closure takes ownership of what it uses. Give it its own
        // handles, so the originals stay usable. Numbers and booleans are copied.
        let mut prelude = Vec::new();
        for capture in &arrow.captures {
            let name = rust_name(&capture.name);
            let counted =
                capture.shared || matches!(capture.ty, Type::Object(_) | Type::Function { .. });
            let handle = if counted {
                format!("Rc::clone(&{name})")
            } else if !is_copy(&capture.ty) {
                format!("{name}.clone()")
            } else {
                continue;
            };
            let handle = self.captured(&capture.ty, handle);
            prelude.push(format!("let {name} = {handle};"));
        }
        if arrow.uses_this {
            let this = Expr {
                // Only the kind matters here.
                ty: Type::Void,
                kind: ExprKind::This,
            };
            let this = self.reference(&this);
            let class = self.class.clone().expect("`this` is only used in a class");
            let this = self.captured(&Type::Object(class), format!("Rc::clone({this})"));
            prelude.push(format!("let this = {this};"));
        }

        let outer_this = self.this_is_local;
        self.this_is_local = true;
        let params = self.arrow_parameters(arrow);
        let closure = self.closure_text(arrow, "move ", &params, None);
        self.this_is_local = outer_this;

        if prelude.is_empty() {
            return format!("Rc::new({closure})");
        }
        // A block: the handles exist only for this closure to take.
        let mut block = String::from("{\n");
        for line in prelude {
            block.push_str(&format!("    {line}\n"));
        }
        block.push_str("    Rc::new(");
        block.push_str(&closure.replace('\n', "\n    "));
        block.push_str(")\n}");
        block
    }

    /// What a closure takes with it. A value that can lead to more closures is
    /// wrapped, so that freeing a long chain of them does not overflow the stack.
    fn captured(&mut self, ty: &Type, handle: String) -> String {
        if !holds_functions(ty, &self.holding_functions) {
            return handle;
        }
        self.uses_captured = true;
        format!("Captured::new({handle})")
    }

    fn arrow_parameters(&mut self, arrow: &Arrow) -> Vec<String> {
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
    fn closure_text(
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
        text
    }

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
    fn inline_arrow(&mut self, arrow: &Arrow, fixed: usize) -> String {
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
