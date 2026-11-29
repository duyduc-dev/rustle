//! Typing expressions.
//!
//! The rules for the two number types:
//!
//! - A literal takes the type its surroundings ask for. In `i % 7` with an `i32`
//!   `i`, the `7` is an `i32`. Anywhere else, a literal is a `number`.
//! - `+ - * %` on two `i32` values gives an `i32`. `/` always gives a `number`,
//!   as in TS, and its literals are always `number`.
//! - An `i32` turns into a `number` by itself when one is needed. The other way
//!   takes `toI32(x)`.
//!
//! Numbers and booleans turn into strings only next to a string: with `+`, `+=`
//! or inside a template literal.
//!
//! Arrays are shared, so their element types must match exactly: an `i32[]` is
//! not a `number[]`.

use tsrs_frontend::ast::{self, BinaryOp, ExprKind, Pos, Type, UnaryOp};

use crate::{Checker, type_name, typed};

impl Checker {
    /// An expression that must have type `target`, converting `i32` to `number`
    /// if needed.
    pub(crate) fn expect(&mut self, expr: &ast::Expr, target: &Type) -> Option<typed::Expr> {
        if let Type::Nullable(inner) = target {
            return self.expect_nullable(expr, inner, target);
        }
        if matches!(expr.kind, ExprKind::Null) {
            let wanted = type_name(target);
            return self.fail_with_help(
                expr.pos,
                format!("`{wanted}` cannot be `null`"),
                format!("declare it as `{wanted} | null`"),
            );
        }
        let checked = self.value(expr, Some(target))?;
        self.convert(expr, checked, target)
    }

    /// A value for a place of type `T | null`.
    fn expect_nullable(
        &mut self,
        expr: &ast::Expr,
        inner: &Type,
        target: &Type,
    ) -> Option<typed::Expr> {
        if matches!(expr.kind, ExprKind::Null) {
            return Some(null(target.clone()));
        }
        let checked = self.raw(expr, Some(inner))?;
        if checked.ty == *target {
            return Some(checked);
        }
        if *inner == Type::Number && checked.ty == Type::Nullable(Box::new(Type::I32)) {
            return Some(typed::Expr {
                ty: target.clone(),
                kind: typed::ExprKind::WidenNullable(Box::new(checked)),
            });
        }
        let converted = self.convert(expr, checked, inner)?;
        Some(wrap(converted))
    }

    /// Makes `checked`, which came from `expr`, a value of type `target`.
    fn convert(
        &mut self,
        expr: &ast::Expr,
        checked: typed::Expr,
        target: &Type,
    ) -> Option<typed::Expr> {
        if checked.ty == *target {
            return Some(checked);
        }
        if checked.ty == Type::I32 && *target == Type::Number {
            return Some(widen(checked));
        }
        if checked.ty == Type::Number && *target == Type::I32 {
            return match literal(expr) {
                Some(value) if value.fract() != 0.0 => self.fail(
                    expr.pos,
                    format!("`{value}` is not a whole number, so it cannot be an `i32`"),
                ),
                Some(value) => self.fail_with_help(
                    expr.pos,
                    format!("`{value}` does not fit in an `i32`"),
                    "an `i32` ranges from -2147483648 to 2147483647",
                ),
                None => self.fail_with_help(
                    expr.pos,
                    "expected `i32`, found `number`",
                    "convert with `toI32(...)`, which drops the fraction",
                ),
            };
        }
        let message = format!(
            "expected `{}`, found `{}`",
            type_name(target),
            type_name(&checked.ty)
        );
        if matches!(&checked.ty, Type::Nullable(inner) if **inner == *target) {
            let help = self.closure_help(expr).unwrap_or_else(|| null_help(expr));
            return self.fail_with_help(expr.pos, message, help);
        }
        if *target == Type::String {
            return self.fail_with_help(expr.pos, message, "use a template literal: `${...}`");
        }
        if matches!(
            (target, &checked.ty),
            (Type::Function { .. }, Type::Function { .. })
        ) {
            return self.fail_with_help(
                expr.pos,
                message,
                "the parameter and return types of a function must match exactly",
            );
        }
        if matches!((target, &checked.ty), (Type::Array(_), Type::Array(_))) {
            return self.fail_with_help(
                expr.pos,
                message,
                "arrays are shared, not copied, so their element types must match exactly",
            );
        }
        self.fail(expr.pos, message)
    }

    /// Like `value`, but a variable keeps its declared type even if narrowed.
    fn raw(&mut self, expr: &ast::Expr, expected: Option<&Type>) -> Option<typed::Expr> {
        match &expr.kind {
            ExprKind::Variable { id, name } => Some(typed::Expr {
                ty: self.variables[id].clone(),
                kind: self.variable_kind(*id, name),
            }),
            _ => self.value(expr, expected),
        }
    }

    /// Reports a use of something that has not been checked for `null`.
    pub(crate) fn may_be_null<T>(&mut self, expr: &ast::Expr, ty: &Type) -> Option<T> {
        let message = format!("{} may be `null`", describe(expr));
        let help = match &expr.kind {
            ExprKind::Member { property, .. } => format!(
                "only variables are narrowed by a check: copy it into one first, \
                 `const {property}: {} = ...;`",
                type_name(ty)
            ),
            _ => self.closure_help(expr).unwrap_or_else(|| null_help(expr)),
        };
        self.fail_with_help(expr.pos, message, help)
    }

    /// Why checking this variable would not help.
    pub(crate) fn closure_help(&self, expr: &ast::Expr) -> Option<String> {
        let ExprKind::Variable { id, name } = &expr.kind else {
            return None;
        };
        self.assigned_by_closures.contains(id).then(|| {
            format!(
                "an arrow function assigns `{name}`, so a check cannot narrow it: copy it into \
                 a `const` and check that"
            )
        })
    }

    /// The condition of an `if` or a loop. TS accepts any value here; tsrs does
    /// not.
    pub(crate) fn condition(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(expr, Some(&Type::Boolean))?;
        if checked.ty == Type::Boolean {
            return Some(checked);
        }
        let subject = match &expr.kind {
            ExprKind::Variable { name, .. } => name.as_str(),
            _ => "...",
        };
        if matches!(checked.ty, Type::Object(_) | Type::Function { .. }) {
            let found = type_name(&checked.ty);
            return self.fail(
                expr.pos,
                format!("a condition must be a `boolean`, found `{found}`"),
            );
        }
        let comparison = match checked.ty {
            Type::Nullable(_) => format!("{subject} !== null"),
            Type::String => format!("{subject} !== \"\""),
            Type::Array(_) => format!("{subject}.length > 0"),
            _ => format!("{subject} !== 0"),
        };
        self.fail_with_help(
            expr.pos,
            format!(
                "a condition must be a `boolean`, found `{}`",
                type_name(&checked.ty)
            ),
            format!("compare explicitly, for example `{comparison}`"),
        )
    }

    /// A call whose result is ignored.
    pub(crate) fn call_statement(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        match &expr.kind {
            // A method may return nothing, which only a statement allows.
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => self.method_call(expr.pos, object, method, args),
            ExprKind::New { .. } => self.value(expr, None),
            ExprKind::Apply { callee, args } => self.apply(expr.pos, callee, args),
            _ => self.call(expr),
        }
    }

    /// An expression turned into a string.
    pub(crate) fn text(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(expr, None)?;
        if !has_text(&checked.ty) {
            return self.no_text(expr.pos, &checked.ty);
        }
        Some(as_text(checked))
    }

    fn no_text<T>(&mut self, pos: Pos, ty: &Type) -> Option<T> {
        let message = format!("cannot turn `{}` into text", type_name(ty));
        if matches!(ty, Type::Nullable(_)) {
            return self.fail_with_help(pos, message, "give a fallback, such as `value ?? \"\"`");
        }
        self.fail(pos, message)
    }

    /// The list a `for ... of` walks.
    pub(crate) fn iterable(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        self.value(expr, None)
    }

    /// An index into a string or an array.
    pub(crate) fn index_value(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        // Whole literals such as `a[0]` are written as integers.
        let checked = self.value(expr, Some(&Type::I32))?;
        if !is_numeric(&checked.ty) {
            let found = type_name(&checked.ty);
            return self.fail(
                expr.pos,
                format!("an index must be a number, found `{found}`"),
            );
        }
        Some(checked)
    }

    /// A call to a function, which may return nothing.
    pub(crate) fn call(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let ExprKind::Call { callee, args } = &expr.kind else {
            unreachable!("the frontend only builds calls here");
        };
        if callee == "toI32" {
            return self.conversion_to_i32(expr.pos, args);
        }
        let signature = self.signatures[callee].clone();
        let args = self.arguments(expr.pos, callee, &signature.params, args)?;
        Some(typed::Expr {
            ty: signature.return_type,
            kind: typed::ExprKind::Call {
                callee: callee.clone(),
                args,
            },
        })
    }

    /// The arguments of a call, checked against the parameter types.
    pub(crate) fn arguments(
        &mut self,
        pos: Pos,
        callee: &str,
        params: &[Type],
        args: &[ast::Expr],
    ) -> Option<Vec<typed::Expr>> {
        if args.len() != params.len() {
            self.wrong_argument_count(pos, callee, params.len(), args.len());
            // Still look for mistakes inside the arguments.
            for arg in args {
                self.value(arg, None);
            }
            return None;
        }
        // Check every argument before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .zip(params)
            .map(|(arg, param)| self.expect(arg, param))
            .collect();
        // A list of `Option`s becomes `None` if any item is `None`.
        checked.into_iter().collect()
    }

    pub(crate) fn wrong_argument_count(
        &mut self,
        pos: Pos,
        callee: &str,
        expected: usize,
        found: usize,
    ) {
        let plural = if expected == 1 { "" } else { "s" };
        self.fail::<()>(
            pos,
            format!("`{callee}` expects {expected} argument{plural}, found {found}"),
        );
    }

    fn conversion_to_i32(&mut self, pos: Pos, args: &[ast::Expr]) -> Option<typed::Expr> {
        let [arg] = args else {
            self.wrong_argument_count(pos, "toI32", 1, args.len());
            return None;
        };
        let checked = self.value(arg, None)?;
        match &checked.ty {
            // Already an `i32`: nothing to convert.
            Type::I32 => Some(checked),
            Type::Number => Some(typed::Expr {
                ty: Type::I32,
                kind: typed::ExprKind::ToI32(Box::new(checked)),
            }),
            other => self.fail(
                arg.pos,
                format!("expected `number`, found `{}`", type_name(other)),
            ),
        }
    }

    /// An expression used for its value. `expected` is a hint that decides the
    /// type of literals; the result may still have another type.
    pub(crate) fn value(
        &mut self,
        expr: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        // A literal that could also be `null` takes the other type.
        let expected = match expected {
            Some(Type::Nullable(inner)) => Some(&**inner),
            other => other,
        };
        match &expr.kind {
            ExprKind::Null => self.fail(
                expr.pos,
                "`null` can only be used where a `T | null` is expected",
            ),
            ExprKind::Coalesce { left, right } => self.coalesce(left, right),
            ExprKind::Arrow(arrow) => self.arrow(arrow),
            ExprKind::FunctionValue(name) => self.function_value(name),
            ExprKind::Apply { callee, args } => {
                let call = self.apply(expr.pos, callee, args)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, "this function does not return a value");
                }
                Some(call)
            }
            ExprKind::Number(value) => Some(number_literal(*value, expected)),
            ExprKind::Boolean(value) => Some(typed::Expr {
                ty: Type::Boolean,
                kind: typed::ExprKind::Boolean(*value),
            }),
            ExprKind::Variable { id, name } => {
                let declared = self.variables[id].clone();
                let variable = typed::Expr {
                    ty: declared.clone(),
                    kind: self.variable_kind(*id, name),
                };
                match declared {
                    Type::Nullable(inner) if self.narrowed.contains(id) => Some(typed::Expr {
                        ty: *inner,
                        kind: typed::ExprKind::Unwrap(Box::new(variable)),
                    }),
                    _ => Some(variable),
                }
            }
            ExprKind::Unary { op, operand } => self.unary(expr, *op, operand, expected),
            ExprKind::Binary { op, left, right } => {
                self.binary(expr.pos, *op, left, right, expected)
            }
            ExprKind::Call { callee, .. } => {
                let call = self.call(expr)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, format!("`{callee}` does not return a value"));
                }
                Some(call)
            }
            ExprKind::String(units) => Some(string_literal(units.clone())),
            ExprKind::Template { texts, values } => self.template(texts, values),
            ExprKind::Array(elements) => self.array_literal(expr.pos, elements, expected),
            ExprKind::Member { object, property } => self.member(expr.pos, object, property),
            ExprKind::This => self.this(expr.pos),
            ExprKind::Object(properties) => self.object_literal(expr.pos, properties, expected),
            ExprKind::New { class, args } => self.new_object(expr.pos, class, args),
            ExprKind::Index { object, index } => self.index(expr.pos, object, index),
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => {
                let call = self.method_call(expr.pos, object, method, args)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, format!("`{method}` does not return a value"));
                }
                Some(call)
            }
        }
    }

    /// `left ?? right`
    fn coalesce(&mut self, left: &ast::Expr, right: &ast::Expr) -> Option<typed::Expr> {
        let checked_left = self.raw(left, None);
        let inner = match checked_left.as_ref().map(|checked| &checked.ty) {
            Some(Type::Nullable(inner)) => (**inner).clone(),
            Some(other) => {
                let found = type_name(other);
                self.value(right, None);
                return self.fail(
                    left.pos,
                    format!("the left side of `??` is a `{found}`, which is never `null`"),
                );
            }
            None => {
                self.value(right, None);
                return None;
            }
        };
        let nullable = |ty: &Type| Type::Nullable(Box::new(ty.clone()));
        let (ty, checked_left, checked_right) = if matches!(right.kind, ExprKind::Null) {
            let ty = nullable(&inner);
            (ty.clone(), checked_left, null(ty))
        } else {
            let checked = self.value(right, Some(&inner))?;
            let gives_number = *without_null(&checked.ty) == Type::Number;
            if inner == Type::I32 && gives_number {
                // An `i32` fallback to a `number` makes the whole thing a `number`.
                let ty = checked.ty.clone();
                let left = checked_left.map(|left| widen_nullable(left, &Type::Number));
                (ty, left, checked)
            } else if checked.ty == nullable(&inner) {
                (checked.ty.clone(), checked_left, checked)
            } else if inner == Type::Number && checked.ty == nullable(&Type::I32) {
                let checked = widen_nullable(checked, &inner);
                (checked.ty.clone(), checked_left, checked)
            } else {
                let converted = self.convert(right, checked, &inner)?;
                (inner, checked_left, converted)
            }
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Coalesce {
                left: Box::new(checked_left?),
                right: Box::new(checked_right),
            },
        })
    }

    fn template(&mut self, texts: &[Vec<u16>], values: &[ast::Expr]) -> Option<typed::Expr> {
        // Check every value before giving up on any of them.
        let values: Vec<Option<typed::Expr>> =
            values.iter().map(|value| self.text(value)).collect();
        let mut parts = vec![string_literal(texts[0].clone())];
        for (value, text) in values.into_iter().zip(&texts[1..]) {
            parts.push(value?);
            parts.push(string_literal(text.clone()));
        }
        Some(concat(parts))
    }

    /// The element type comes from the surroundings if they give one, and
    /// otherwise from the first element.
    fn array_literal(
        &mut self,
        pos: Pos,
        elements: &[ast::Expr],
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let mut items = Vec::new();
        let element = match expected {
            Some(Type::Array(element)) => (**element).clone(),
            _ => {
                let Some(first) = elements.first() else {
                    return self.fail_with_help(
                        pos,
                        "cannot tell the element type of an empty array",
                        "declare a variable with a type, such as `const items: number[] = []`",
                    );
                };
                let first = self.value(first, None)?;
                let element = first.ty.clone();
                items.push(Some(first));
                element
            }
        };
        // Check every element before giving up on any of them.
        for item in &elements[items.len()..] {
            items.push(self.expect(item, &element));
        }
        Some(typed::Expr {
            ty: Type::Array(Box::new(element)),
            kind: typed::ExprKind::ArrayLiteral(items.into_iter().collect::<Option<Vec<_>>>()?),
        })
    }

    fn index(&mut self, pos: Pos, object: &ast::Expr, index: &ast::Expr) -> Option<typed::Expr> {
        let object_ast = object;
        let object = self.value(object, None);
        let index = self.index_value(index);
        let (object, index) = (object?, index?);
        if matches!(object.ty, Type::Nullable(_)) {
            return self.may_be_null(object_ast, &object.ty);
        }
        let (object, index) = (Box::new(object), Box::new(index));
        match &object.ty {
            Type::String => Some(typed::Expr {
                ty: Type::String,
                kind: typed::ExprKind::CharAt { object, index },
            }),
            Type::Array(element) => Some(typed::Expr {
                ty: (**element).clone(),
                kind: typed::ExprKind::ElementAt { object, index },
            }),
            other => {
                let found = type_name(other);
                self.fail(pos, format!("`{found}` cannot be indexed"))
            }
        }
    }

    /// Strings have `slice`, arrays have `push` and `pop`, and classes have
    /// their own methods.
    fn method_call(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let object_ast = object;
        let object = self.value(object, None)?;
        if matches!(object.ty, Type::Nullable(_)) {
            return self.may_be_null(object_ast, &object.ty);
        }
        let found = type_name(&object.ty);
        let message = format!("method `{method}` is not supported on `{found}`");
        match (object.ty.clone(), method) {
            (Type::Object(name), _) => self.own_method_call(pos, object, &name, method, args),
            (Type::String, "slice") => self.slice(pos, object, args),
            (Type::Array(element), "push") => {
                let [arg] = args else {
                    self.wrong_argument_count(pos, "push", 1, args.len());
                    return None;
                };
                Some(typed::Expr {
                    ty: Type::I32,
                    kind: typed::ExprKind::Push {
                        value: Box::new(self.expect(arg, &element)?),
                        object: Box::new(object),
                    },
                })
            }
            (Type::Array(element), "pop") => {
                if !args.is_empty() {
                    self.wrong_argument_count(pos, "pop", 0, args.len());
                    return None;
                }
                Some(typed::Expr {
                    ty: *element,
                    kind: typed::ExprKind::Pop(Box::new(object)),
                })
            }
            (Type::String, _) => {
                self.fail_with_help(pos, message, "strings support `slice` so far")
            }
            (Type::Array(element), name) if array_method(name).is_some() => {
                let method = array_method(name).expect("just checked");
                self.array_call(pos, object, *element, name, method, args)
            }
            (Type::Array(_), name) => {
                let help = if name == "find" {
                    "`find` can return `undefined`: use `findIndex`"
                } else {
                    "arrays support `push`, `pop`, `map`, `filter`, `forEach`, `reduce`, \
                     `some`, `every` and `findIndex` so far"
                };
                self.fail_with_help(pos, message, help)
            }
            _ => self.fail(pos, message),
        }
    }

    fn slice(&mut self, pos: Pos, object: typed::Expr, args: &[ast::Expr]) -> Option<typed::Expr> {
        if args.len() > 2 {
            let found = args.len();
            return self.fail(
                pos,
                format!("`slice` expects at most 2 arguments, found {found}"),
            );
        }
        let mut bounds = Vec::new();
        for arg in args {
            let checked = self.value(arg, None);
            bounds.push(match checked {
                Some(checked) if !is_numeric(&checked.ty) => {
                    let found = type_name(&checked.ty);
                    self.fail(arg.pos, format!("expected `number`, found `{found}`"))
                }
                other => other,
            });
        }
        let bounds = bounds.into_iter().collect::<Option<Vec<_>>>()?;
        let mut bounds = bounds.into_iter().map(Box::new);
        Some(typed::Expr {
            ty: Type::String,
            kind: typed::ExprKind::Slice {
                object: Box::new(object),
                start: bounds.next(),
                end: bounds.next(),
            },
        })
    }

    fn unary(
        &mut self,
        expr: &ast::Expr,
        op: UnaryOp,
        operand: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        // `-2147483648` fits in an `i32` although `2147483648` does not.
        if let Some(value) = literal(expr)
            && expected == Some(&Type::I32)
            && fits_i32(value)
        {
            return Some(number_literal(value, expected));
        }
        let hint = match op {
            UnaryOp::Negate => expected,
            UnaryOp::Not => None,
        };
        let checked = self.value(operand, hint)?;
        let (accepted, symbol, needs) = match op {
            UnaryOp::Negate => (is_numeric(&checked.ty), "-", "a number"),
            UnaryOp::Not => (checked.ty == Type::Boolean, "!", "a `boolean`"),
        };
        if !accepted {
            let found = type_name(&checked.ty);
            return self.fail(
                expr.pos,
                format!("operator `{symbol}` needs {needs}, found `{found}`"),
            );
        }
        Some(typed::Expr {
            ty: checked.ty.clone(),
            kind: typed::ExprKind::Unary {
                op,
                operand: Box::new(checked),
            },
        })
    }

    fn binary(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        use BinaryOp::*;
        if matches!(op, Equal | NotEqual)
            && (matches!(left.kind, ExprKind::Null) || matches!(right.kind, ExprKind::Null))
        {
            return self.null_comparison(pos, op, left, right);
        }
        // Only the result of `+ - * %` has the type of its operands.
        let hint = match op {
            Add | Subtract | Multiply | Remainder => expected,
            _ => None,
        };
        let (left, right) = if op == Divide {
            // Both sides become `number` anyway, so a literal must not adapt to
            // an `i32` neighbor: that would lose the sign of `-0`.
            (self.value(left, None), self.value(right, None))
        } else if matches!(op, And | Or) {
            // The right side runs only when the left side allows it, so it may
            // rely on what that proves.
            let facts = self.facts(left);
            let checked_left = self.value(left, None);
            let before = self.narrowed.clone();
            let proved = if op == And {
                facts.when_true
            } else {
                facts.when_false
            };
            self.narrowed.extend(proved);
            let checked_right = self.value(right, None);
            self.narrowed = before;
            (checked_left, checked_right)
        } else {
            self.operands(left, right, hint)
        };
        let (left, right) = (left?, right?);
        let (a, b) = (left.ty.clone(), right.ty.clone());

        let either_nullable = matches!(a, Type::Nullable(_)) || matches!(b, Type::Nullable(_));
        if matches!(op, Equal | NotEqual) && either_nullable {
            return self.nullable_comparison(pos, op, left, right);
        }

        // `+` with a string on either side joins text.
        if op == Add && (a == Type::String || b == Type::String) {
            for ty in [&a, &b] {
                if !has_text(ty) {
                    return self.no_text(pos, ty);
                }
            }
            return Some(concat(vec![as_text(left), as_text(right)]));
        }

        let both_string = a == Type::String && b == Type::String;
        let both_boolean = a == Type::Boolean && b == Type::Boolean;
        // Objects compare by identity, as in JS.
        let same_object = a == b && matches!(a, Type::Object(_));
        let both_numeric = is_numeric(&a) && is_numeric(&b);
        let needs = match op {
            And | Or if !both_boolean => Some("`boolean` operands"),
            Add | Subtract | Multiply | Divide | Remainder | Less | LessEqual | Greater
            | GreaterEqual
                if !both_numeric =>
            {
                Some("numbers")
            }
            _ => None,
        };
        if let Some(needs) = needs {
            let message = format!(
                "operator `{}` needs {needs}, found `{}` and `{}`",
                symbol(op),
                type_name(&a),
                type_name(&b)
            );
            if either_nullable {
                let help = "check for `null` first, or give a fallback with `??`";
                return self.fail_with_help(pos, message, help);
            }
            return self.fail(pos, message);
        }
        let comparable = both_boolean || both_numeric || both_string || same_object;
        if matches!(op, Equal | NotEqual) && !comparable {
            if matches!((&a, &b), (Type::Array(_), Type::Array(_))) {
                return self.fail(pos, "comparing arrays is not supported yet");
            }
            return self.fail(
                pos,
                format!(
                    "cannot compare `{}` with `{}`",
                    type_name(&a),
                    type_name(&b)
                ),
            );
        }

        // Two `i32` values stay `i32`. A mix becomes two `number`s, and so does
        // anything divided.
        let keep = both_boolean || both_string || same_object || (a == b && op != Divide);
        let (left, right) = if keep {
            (left, right)
        } else {
            (to_number(left), to_number(right))
        };
        let ty = match op {
            Add | Subtract | Multiply | Remainder => left.ty.clone(),
            Divide => Type::Number,
            Equal | NotEqual | Less | LessEqual | Greater | GreaterEqual | And | Or => {
                Type::Boolean
            }
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
        })
    }

    /// `value === null` and `value !== null`
    fn null_comparison(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
    ) -> Option<typed::Expr> {
        let other = match (&left.kind, &right.kind) {
            (ExprKind::Null, ExprKind::Null) => {
                return self.fail(pos, "comparing `null` with `null` is always the same");
            }
            (ExprKind::Null, _) => right,
            _ => left,
        };
        let checked = self.raw(other, None)?;
        if !matches!(checked.ty, Type::Nullable(_)) {
            let found = type_name(&checked.ty);
            return self.fail(pos, format!("a `{found}` is never `null`"));
        }
        Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::IsNull {
                value: Box::new(checked),
                negated: op == BinaryOp::NotEqual,
            },
        })
    }

    /// `===` or `!==` where at least one side may be null.
    fn nullable_comparison(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: typed::Expr,
        right: typed::Expr,
    ) -> Option<typed::Expr> {
        let a = without_null(&left.ty).clone();
        let b = without_null(&right.ty).clone();
        let numbers = is_numeric(&a) && is_numeric(&b);
        let comparable = matches!(a, Type::Boolean | Type::String | Type::Object(_));
        if matches!((&a, &b), (Type::Array(_), Type::Array(_))) {
            return self.fail(pos, "comparing arrays is not supported yet");
        }
        if !(numbers || (a == b && comparable)) {
            return self.fail(
                pos,
                format!(
                    "cannot compare `{}` with `{}`",
                    type_name(&left.ty),
                    type_name(&right.ty)
                ),
            );
        }
        // Both sides become `T | null` with the same `T`.
        let inner = if a == b { a } else { Type::Number };
        let adapt = |side: typed::Expr| {
            let target = Type::Nullable(Box::new(inner.clone()));
            if side.ty == target {
                side
            } else if matches!(side.ty, Type::Nullable(_)) {
                typed::Expr {
                    ty: target,
                    kind: typed::ExprKind::WidenNullable(Box::new(side)),
                }
            } else if inner == Type::Number {
                wrap(to_number(side))
            } else {
                wrap(side)
            }
        };
        Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::Binary {
                op,
                left: Box::new(adapt(left)),
                right: Box::new(adapt(right)),
            },
        })
    }

    /// Types both sides of an operator. If one side is made of literals only, it
    /// is typed second, using the other side's type as its hint.
    fn operands(
        &mut self,
        left: &ast::Expr,
        right: &ast::Expr,
        hint: Option<&Type>,
    ) -> (Option<typed::Expr>, Option<typed::Expr>) {
        match (is_constant(left), is_constant(right)) {
            (true, false) => {
                let right = self.value(right, hint);
                let hint = right.as_ref().map(|r| r.ty.clone()).or(hint.cloned());
                (self.value(left, hint.as_ref()), right)
            }
            (false, true) => {
                let left = self.value(left, hint);
                let hint = left.as_ref().map(|l| l.ty.clone()).or(hint.cloned());
                (left, self.value(right, hint.as_ref()))
            }
            _ => (self.value(left, hint), self.value(right, hint)),
        }
    }
}

fn null(ty: Type) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::Null,
    }
}

/// Turns an `i32 | null` into a `number | null`.
fn widen_nullable(expr: typed::Expr, number: &Type) -> typed::Expr {
    typed::Expr {
        ty: Type::Nullable(Box::new(number.clone())),
        kind: typed::ExprKind::WidenNullable(Box::new(expr)),
    }
}

/// Turns a `T` into a `T | null`.
fn wrap(expr: typed::Expr) -> typed::Expr {
    typed::Expr {
        ty: Type::Nullable(Box::new(expr.ty.clone())),
        kind: typed::ExprKind::Wrap(Box::new(expr)),
    }
}

fn without_null(ty: &Type) -> &Type {
    match ty {
        Type::Nullable(inner) => inner,
        other => other,
    }
}

/// How an error message refers to an expression.
fn describe(expr: &ast::Expr) -> String {
    match &expr.kind {
        ExprKind::Variable { name, .. } => format!("`{name}`"),
        ExprKind::Member { object, property } => match &object.kind {
            ExprKind::Variable { name, .. } => format!("`{name}.{property}`"),
            ExprKind::This => format!("`this.{property}`"),
            _ => format!("property `{property}`"),
        },
        _ => "this value".to_string(),
    }
}

/// How to deal with a value that may be null.
fn null_help(expr: &ast::Expr) -> String {
    match &expr.kind {
        ExprKind::Variable { name, .. } => format!(
            "check it first, `if ({name} !== null) {{ ... }}`, or give a fallback with `??`"
        ),
        ExprKind::Member { .. } => "only variables are narrowed by a check: copy it into a \
                                    variable first, or give a fallback with `??`"
            .to_string(),
        _ => "check for `null` first, or give a fallback with `??`".to_string(),
    }
}

/// `current op value`, wrapped back into `T | null`, for a narrowed `current`.
pub(crate) fn updated(current: typed::Expr, op: ast::AssignOp, value: typed::Expr) -> typed::Expr {
    let ty = without_null(&current.ty).clone();
    let current = typed::Expr {
        ty: ty.clone(),
        kind: typed::ExprKind::Unwrap(Box::new(current)),
    };
    let kind = if ty == Type::String {
        typed::ExprKind::Concat(vec![current, value])
    } else {
        let op = match op {
            ast::AssignOp::Subtract => BinaryOp::Subtract,
            ast::AssignOp::Multiply => BinaryOp::Multiply,
            ast::AssignOp::Divide => BinaryOp::Divide,
            ast::AssignOp::Remainder => BinaryOp::Remainder,
            ast::AssignOp::Add | ast::AssignOp::Set => BinaryOp::Add,
        };
        typed::ExprKind::Binary {
            op,
            left: Box::new(current),
            right: Box::new(value),
        }
    };
    wrap(typed::Expr { ty, kind })
}

/// Made of literals and `+ - * %` only, so it can become either number type.
fn is_constant(expr: &ast::Expr) -> bool {
    match &expr.kind {
        ExprKind::Number(_) => true,
        ExprKind::Unary {
            op: UnaryOp::Negate,
            operand,
        } => is_constant(operand),
        ExprKind::Binary { op, left, right } => {
            matches!(
                op,
                BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply | BinaryOp::Remainder
            ) && is_constant(left)
                && is_constant(right)
        }
        _ => false,
    }
}

/// The value of `7` or `-7`.
fn literal(expr: &ast::Expr) -> Option<f64> {
    match &expr.kind {
        ExprKind::Number(value) => Some(*value),
        ExprKind::Unary {
            op: UnaryOp::Negate,
            operand,
        } => match operand.kind {
            ExprKind::Number(value) => Some(-value),
            _ => None,
        },
        _ => None,
    }
}

fn fits_i32(value: f64) -> bool {
    value.fract() == 0.0 && value >= f64::from(i32::MIN) && value <= f64::from(i32::MAX)
}

fn number_literal(value: f64, expected: Option<&Type>) -> typed::Expr {
    if expected == Some(&Type::I32) && fits_i32(value) {
        typed::Expr {
            ty: Type::I32,
            kind: typed::ExprKind::Integer(value as i32),
        }
    } else {
        typed::Expr {
            ty: Type::Number,
            kind: typed::ExprKind::Number(value),
        }
    }
}

fn is_numeric(ty: &Type) -> bool {
    matches!(ty, Type::Number | Type::I32)
}

/// Can a value of this type be turned into a string?
fn has_text(ty: &Type) -> bool {
    matches!(ty, Type::String | Type::Number | Type::I32 | Type::Boolean)
}

/// Turns an `i32` expression into a `number` one.
fn widen(expr: typed::Expr) -> typed::Expr {
    let kind = match expr.kind {
        // A literal can simply be written as a `number`.
        typed::ExprKind::Integer(value) => typed::ExprKind::Number(f64::from(value)),
        kind => typed::ExprKind::Widen(Box::new(typed::Expr { ty: expr.ty, kind })),
    };
    typed::Expr {
        ty: Type::Number,
        kind,
    }
}

fn to_number(expr: typed::Expr) -> typed::Expr {
    if expr.ty == Type::I32 {
        widen(expr)
    } else {
        expr
    }
}

fn array_method(name: &str) -> Option<typed::ArrayMethod> {
    use typed::ArrayMethod as Method;
    Some(match name {
        "map" => Method::Map,
        "filter" => Method::Filter,
        "forEach" => Method::ForEach,
        "reduce" => Method::Reduce,
        "some" => Method::Some,
        "every" => Method::Every,
        "findIndex" => Method::FindIndex,
        _ => return None,
    })
}

fn string_literal(units: Vec<u16>) -> typed::Expr {
    typed::Expr {
        ty: Type::String,
        kind: typed::ExprKind::String(units),
    }
}

/// Wraps a number or boolean in a conversion to string.
fn as_text(expr: typed::Expr) -> typed::Expr {
    if expr.ty == Type::String {
        expr
    } else {
        typed::Expr {
            ty: Type::String,
            kind: typed::ExprKind::ToStr(Box::new(expr)),
        }
    }
}

/// Joins strings. Nested joins are flattened, so `a + b + c` is one operation,
/// and empty literals are dropped.
fn concat(parts: Vec<typed::Expr>) -> typed::Expr {
    let mut flat = Vec::new();
    for part in parts {
        match part.kind {
            typed::ExprKind::Concat(inner) => flat.extend(inner),
            typed::ExprKind::String(ref units) if units.is_empty() => {}
            _ => flat.push(part),
        }
    }
    match flat.len() {
        0 => string_literal(Vec::new()),
        1 => flat.remove(0),
        _ => typed::Expr {
            ty: Type::String,
            kind: typed::ExprKind::Concat(flat),
        },
    }
}

fn symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Remainder => "%",
        BinaryOp::Equal => "===",
        BinaryOp::NotEqual => "!==",
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
    }
}
