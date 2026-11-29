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

use tsrs_frontend::ast::{self, BinaryOp, ExprKind, Pos, Type, UnaryOp};

use crate::{Checker, type_name, typed};

impl Checker {
    /// An expression that must have type `target`, converting `i32` to `number`
    /// if needed.
    pub(crate) fn expect(&mut self, expr: &ast::Expr, target: Type) -> Option<typed::Expr> {
        let checked = self.value(expr, Some(target))?;
        if checked.ty == target {
            return Some(checked);
        }
        if checked.ty == Type::I32 && target == Type::Number {
            return Some(widen(checked));
        }
        if checked.ty == Type::Number && target == Type::I32 {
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
            type_name(checked.ty)
        );
        if target == Type::String {
            return self.fail_with_help(expr.pos, message, "use a template literal: `${...}`");
        }
        self.fail(expr.pos, message)
    }

    /// The condition of an `if` or a loop. TS accepts any value here; tsrs does
    /// not.
    pub(crate) fn condition(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(expr, Some(Type::Boolean))?;
        if checked.ty == Type::Boolean {
            return Some(checked);
        }
        let subject = match &expr.kind {
            ExprKind::Variable { name, .. } => name.as_str(),
            _ => "...",
        };
        let zero = if checked.ty == Type::String {
            "\"\""
        } else {
            "0"
        };
        self.fail_with_help(
            expr.pos,
            format!(
                "a condition must be a `boolean`, found `{}`",
                type_name(checked.ty)
            ),
            format!("compare explicitly, for example `{subject} !== {zero}`"),
        )
    }

    /// A call whose result is ignored.
    pub(crate) fn call_statement(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        match expr.kind {
            ExprKind::MethodCall { .. } => self.value(expr, None),
            _ => self.call(expr),
        }
    }

    /// An expression turned into a string.
    pub(crate) fn text(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(expr, None)?;
        Some(as_text(checked))
    }

    /// A call to a function, which may return nothing.
    pub(crate) fn call(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let ExprKind::Call { callee, args } = &expr.kind else {
            unreachable!("the frontend only builds calls here");
        };
        if callee == "toI32" {
            return self.conversion_to_i32(expr.pos, args);
        }
        let signature = &self.signatures[callee];
        let (params, return_type) = (signature.params.clone(), signature.return_type);
        if args.len() != params.len() {
            self.wrong_argument_count(expr.pos, callee, params.len(), args.len());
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
        Some(typed::Expr {
            ty: return_type,
            kind: typed::ExprKind::Call {
                callee: callee.clone(),
                // A list of `Option`s becomes `None` if any item is `None`.
                args: checked.into_iter().collect::<Option<Vec<_>>>()?,
            },
        })
    }

    fn wrong_argument_count(&mut self, pos: Pos, callee: &str, expected: usize, found: usize) {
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
        match checked.ty {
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
    fn value(&mut self, expr: &ast::Expr, expected: Option<Type>) -> Option<typed::Expr> {
        match &expr.kind {
            ExprKind::Number(value) => Some(number_literal(*value, expected)),
            ExprKind::Boolean(value) => Some(typed::Expr {
                ty: Type::Boolean,
                kind: typed::ExprKind::Boolean(*value),
            }),
            ExprKind::Variable { id, name } => Some(typed::Expr {
                ty: self.variables[id],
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
            ExprKind::Length(object) => self.length(expr.pos, object),
            ExprKind::Index { object, index } => self.index(expr.pos, object, index),
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => self.method_call(expr.pos, object, method, args),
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

    fn length(&mut self, pos: Pos, object: &ast::Expr) -> Option<typed::Expr> {
        let object = self.value(object, None)?;
        if object.ty != Type::String {
            return self.fail(
                pos,
                format!(
                    "property `length` does not exist on `{}`",
                    type_name(object.ty)
                ),
            );
        }
        Some(typed::Expr {
            ty: Type::I32,
            kind: typed::ExprKind::Length(Box::new(object)),
        })
    }

    fn index(&mut self, pos: Pos, object: &ast::Expr, index: &ast::Expr) -> Option<typed::Expr> {
        let object = self.value(object, None);
        let index_pos = index.pos;
        let index = self.value(index, None);
        let (object, index) = (object?, index?);
        if object.ty != Type::String {
            return self.fail(pos, format!("`{}` cannot be indexed", type_name(object.ty)));
        }
        if !is_numeric(index.ty) {
            return self.fail(
                index_pos,
                format!("an index must be a number, found `{}`", type_name(index.ty)),
            );
        }
        Some(typed::Expr {
            ty: Type::String,
            kind: typed::ExprKind::CharAt {
                object: Box::new(object),
                index: Box::new(index),
            },
        })
    }

    /// `slice` is the only method so far.
    fn method_call(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let object = self.value(object, None)?;
        if object.ty != Type::String || method != "slice" {
            let message = format!(
                "method `{method}` is not supported on `{}`",
                type_name(object.ty)
            );
            if object.ty == Type::String {
                return self.fail_with_help(pos, message, "strings support `slice` so far");
            }
            return self.fail(pos, message);
        }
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
                Some(checked) if !is_numeric(checked.ty) => self.fail(
                    arg.pos,
                    format!("expected `number`, found `{}`", type_name(checked.ty)),
                ),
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
        expected: Option<Type>,
    ) -> Option<typed::Expr> {
        // `-2147483648` fits in an `i32` although `2147483648` does not.
        if let Some(value) = literal(expr)
            && expected == Some(Type::I32)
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
            UnaryOp::Negate => (is_numeric(checked.ty), "-", "a number"),
            UnaryOp::Not => (checked.ty == Type::Boolean, "!", "a `boolean`"),
        };
        if !accepted {
            let found = type_name(checked.ty);
            return self.fail(
                expr.pos,
                format!("operator `{symbol}` needs {needs}, found `{found}`"),
            );
        }
        Some(typed::Expr {
            ty: checked.ty,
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
        expected: Option<Type>,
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
        let (a, b) = (left.ty, right.ty);

        // `+` with a string on either side joins text.
        if op == Add && (a == Type::String || b == Type::String) {
            return Some(concat(vec![as_text(left), as_text(right)]));
        }

        let both_string = a == Type::String && b == Type::String;
        let both_boolean = a == Type::Boolean && b == Type::Boolean;
        let both_numeric = is_numeric(a) && is_numeric(b);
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
                    type_name(a),
                    type_name(b)
                ),
            );
        }
        if matches!(op, Equal | NotEqual) && !both_boolean && !both_numeric && !both_string {
            return self.fail(
                pos,
                format!("cannot compare `{}` with `{}`", type_name(a), type_name(b)),
            );
        }

        // Two `i32` values stay `i32`. A mix becomes two `number`s, and so does
        // anything divided.
        let keep = both_boolean || both_string || (a == b && op != Divide);
        let (left, right) = if keep {
            (left, right)
        } else {
            (to_number(left), to_number(right))
        };
        let ty = match op {
            Add | Subtract | Multiply | Remainder => left.ty,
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
        hint: Option<Type>,
    ) -> (Option<typed::Expr>, Option<typed::Expr>) {
        match (is_constant(left), is_constant(right)) {
            (true, false) => {
                let right = self.value(right, hint);
                let hint = right.as_ref().map(|r| r.ty).or(hint);
                (self.value(left, hint), right)
            }
            (false, true) => {
                let left = self.value(left, hint);
                let hint = left.as_ref().map(|l| l.ty).or(hint);
                (left, self.value(right, hint))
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

fn number_literal(value: f64, expected: Option<Type>) -> typed::Expr {
    if expected == Some(Type::I32) && fits_i32(value) {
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

fn is_numeric(ty: Type) -> bool {
    matches!(ty, Type::Number | Type::I32)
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
