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
        let checked = self.value(expr, Some(target))?;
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
        if *target == Type::String {
            return self.fail_with_help(expr.pos, message, "use a template literal: `${...}`");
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
        if matches!(checked.ty, Type::Object(_)) {
            let found = type_name(&checked.ty);
            return self.fail(
                expr.pos,
                format!("a condition must be a `boolean`, found `{found}`"),
            );
        }
        let comparison = match checked.ty {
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
            _ => self.call(expr),
        }
    }

    /// An expression turned into a string.
    pub(crate) fn text(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(expr, None)?;
        if !has_text(&checked.ty) {
            let found = type_name(&checked.ty);
            return self.fail(expr.pos, format!("cannot turn `{found}` into text"));
        }
        Some(as_text(checked))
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
        match &expr.kind {
            ExprKind::Number(value) => Some(number_literal(*value, expected)),
            ExprKind::Boolean(value) => Some(typed::Expr {
                ty: Type::Boolean,
                kind: typed::ExprKind::Boolean(*value),
            }),
            ExprKind::Variable { id, name } => Some(typed::Expr {
                ty: self.variables[id].clone(),
                kind: typed::ExprKind::Variable(name.clone()),
            }),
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
        let object = self.value(object, None);
        let index = self.index_value(index);
        let (object, index) = (object?, index?);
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
        let object = self.value(object, None)?;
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
            (Type::Array(_), _) => {
                self.fail_with_help(pos, message, "arrays support `push` and `pop` so far")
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
        // Only the result of `+ - * %` has the type of its operands.
        let hint = match op {
            Add | Subtract | Multiply | Remainder => expected,
            _ => None,
        };
        let (left, right) = if op == Divide {
            // Both sides become `number` anyway, so a literal must not adapt to
            // an `i32` neighbor: that would lose the sign of `-0`.
            (self.value(left, None), self.value(right, None))
        } else {
            self.operands(left, right, hint)
        };
        let (left, right) = (left?, right?);
        let (a, b) = (left.ty.clone(), right.ty.clone());

        // `+` with a string on either side joins text.
        if op == Add && (a == Type::String || b == Type::String) {
            for ty in [&a, &b] {
                if !has_text(ty) {
                    let found = type_name(ty);
                    return self.fail(pos, format!("cannot turn `{found}` into text"));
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
            return self.fail(
                pos,
                format!(
                    "operator `{}` needs {needs}, found `{}` and `{}`",
                    symbol(op),
                    type_name(&a),
                    type_name(&b)
                ),
            );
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
