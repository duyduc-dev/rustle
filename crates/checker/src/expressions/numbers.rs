//! `Number`, `parseInt`, `toFixed` and the like.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, NumberFn};
use tsrs_frontend::ast::{self, Pos, Type};

fn number_op(ty: Type, func: NumberFn, args: Vec<typed::Expr>) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::NumberOp { func, args },
    }
}

impl Checker {
    pub(crate) fn number_call(
        &mut self,
        pos: Pos,
        func: NumberFn,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        use NumberFn::*;
        let (required, most) = match func {
            MaxSafeInteger | MinSafeInteger | Epsilon | MaxValue | MinValue | NotANumber
            | PositiveInfinity | NegativeInfinity => (0, 0),
            ParseInt => (1, 2),
            Filled => (2, 2),
            FromCharCode => (0, usize::MAX),
            _ => (1, 1),
        };
        self.argument_range(pos, func.name(), args.len(), required, most)?;
        if func == Convert {
            return self.number_conversion(&args[0]);
        }
        if func == Range {
            let length = self.expect(&args[0], &Type::Number)?;
            let ty = Type::Array(Box::new(Type::I32), ast::Access::Full);
            return Some(number_op(ty, Range, vec![length]));
        }
        if func == Filled {
            return self.filled_array(&args[0], &args[1]);
        }
        // Every argument is checked before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .enumerate()
            .map(|(at, arg)| match func {
                // The text, then the radix.
                ParseInt | ParseFloat if at == 0 => self.expect(arg, &Type::String),
                EncodeUriComponent | DecodeUriComponent | EncodeUri | DecodeUri => {
                    self.expect(arg, &Type::String)
                }
                _ => self.expect(arg, &Type::Number),
            })
            .collect();
        let args = checked.into_iter().collect::<Option<Vec<_>>>()?;
        let ty = match func {
            IsNaN | IsFinite | IsInteger | IsSafeInteger => Type::Boolean,
            FromCharCode | EncodeUriComponent | DecodeUriComponent | EncodeUri | DecodeUri => {
                Type::String
            }
            _ => Type::Number,
        };
        Some(number_op(ty, func, args))
    }

    /// `new Array(n).fill(value)`: `n` items that are all the value.
    fn filled_array(&mut self, length: &ast::Expr, value: &ast::Expr) -> Option<typed::Expr> {
        let length = self.expect(length, &Type::Number)?;
        let held = self.value(value, None)?;
        let item = match held.ty {
            Type::Number | Type::I32 | Type::Boolean | Type::String => held.ty.clone(),
            Type::Text(_) => Type::String,
            ref other => {
                let found = type_name(other);
                let message = format!("`fill` cannot take `{found}`");
                return self.fail_with_help(
                    value.pos,
                    message,
                    "it takes a number, text or a boolean",
                );
            }
        };
        let held = self.convert(value, held, &item)?;
        let ty = Type::Array(Box::new(item), ast::Access::Full);
        Some(number_op(ty, NumberFn::Filled, vec![length, held]))
    }

    /// `Number(value)` on text, a boolean or a number.
    fn number_conversion(&mut self, arg: &ast::Expr) -> Option<typed::Expr> {
        let value = self.value(arg, None)?;
        match value.ty {
            Type::String | Type::Boolean => {
                Some(number_op(Type::Number, NumberFn::Convert, vec![value]))
            }
            // A number stays what it is.
            Type::Number | Type::I32 => self.convert(arg, value, &Type::Number),
            ref other => {
                let found = type_name(other);
                let message = format!("`Number` cannot convert `{found}`");
                self.fail_with_help(arg.pos, message, "it takes text, a boolean or a number")
            }
        }
    }

    /// A method of a number or a boolean: `toFixed` and `toString`.
    pub(crate) fn plain_method(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let numeric = matches!(object.ty, Type::Number | Type::I32);
        match method {
            "toString" if numeric && args.len() == 1 => {
                let radix = self.expect(&args[0], &Type::Number)?;
                let value = crate::conversions::to_number(object);
                Some(number_op(
                    Type::String,
                    NumberFn::ToRadix,
                    vec![value, radix],
                ))
            }
            "toString" => {
                let most = if numeric { 1 } else { 0 };
                self.argument_range(pos, method, args.len(), 0, most)?;
                Some(typed::Expr {
                    ty: Type::String,
                    kind: typed::ExprKind::ToStr(Box::new(object)),
                })
            }
            "toFixed" if numeric => {
                self.argument_range(pos, method, args.len(), 0, 1)?;
                let digits = match args.first() {
                    Some(digits) => Some(self.expect(digits, &Type::Number)?),
                    None => None,
                };
                let value = crate::conversions::to_number(object);
                let args = [value].into_iter().chain(digits).collect();
                Some(number_op(Type::String, NumberFn::ToFixed, args))
            }
            // The locale as text such as `"en-US"`; the options object is not
            // supported.
            "toLocaleString" if numeric => {
                self.argument_range(pos, method, args.len(), 0, 1)?;
                let locale = match args.first() {
                    Some(locale) => Some(self.expect(locale, &Type::String)?),
                    None => None,
                };
                let value = crate::conversions::to_number(object);
                let args = [value].into_iter().chain(locale).collect();
                Some(number_op(Type::String, NumberFn::ToLocale, args))
            }
            "toExponential" | "toPrecision" if numeric => {
                self.argument_range(pos, method, args.len(), 0, 1)?;
                let digits = match args.first() {
                    Some(digits) => Some(self.expect(digits, &Type::Number)?),
                    None => None,
                };
                let value = crate::conversions::to_number(object);
                // `toPrecision()` with no digits is `toString()`.
                if digits.is_none() && method == "toPrecision" {
                    return Some(typed::Expr {
                        ty: Type::String,
                        kind: typed::ExprKind::ToStr(Box::new(value)),
                    });
                }
                let func = if method == "toPrecision" {
                    NumberFn::ToPrecision
                } else {
                    NumberFn::ToExponential
                };
                let args = [value].into_iter().chain(digits).collect();
                Some(number_op(Type::String, func, args))
            }
            _ => {
                let found = type_name(&object.ty);
                let message = format!("method `{method}` is not supported on `{found}`");
                let help = if numeric {
                    "numbers support `toFixed`, `toString`, `toLocaleString`, `toPrecision` and `toExponential` so far"
                } else {
                    "booleans support `toString` only"
                };
                self.fail_with_help(pos, message, help)
            }
        }
    }
}
